//! Direct YouTube Music audio resolution and byte-range streaming.
//!
//! Mirrors BitChord-PC-Custom's anonymous playback path (`innertube.rs`,
//! `ytmapi.rs` visitor data, and `stream.rs`):
//! 1. Reads an anonymous `visitorData` token from `music.youtube.com`.
//! 2. Calls `/youtubei/v1/player` with the `VISIONOS` client, which returns
//!    unciphered audio stream URLs requiring neither JS signature eval nor a PO token.
//! 3. Streams requested byte ranges from `googlevideo.com` via `stream://`
//!    (`https://stream.localhost/<videoId>`), keeping raw CDN URLs in Rust and
//!    transparently refreshing expired (HTTP 403) stream URLs.

use reqwest::{header, redirect, Client, StatusCode, Url};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::http::{Request, Response};
use tokio::sync::Mutex;

const VISIONOS_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
const WEB_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";
const CONSENT_COOKIE: &str = "SOCS=CAISAiAD";
const MUSIC_ORIGIN: &str = "https://music.youtube.com";
const YOUTUBE_ORIGIN: &str = "https://www.youtube.com";
const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const VISIONOS_VERSION: &str = "1.02";

const VISITOR_TTL: Duration = Duration::from_secs(24 * 3600);
const STREAM_TTL: Duration = Duration::from_secs(4 * 3600);
const MAX_CACHED_STREAMS: usize = 32;
const RANGE_CHUNK: u64 = 512 * 1024;
const MAX_FULL_BYTES: u64 = 32 * 1024 * 1024;
const MAX_REFRESHES: u32 = 2;

const ALLOWED_ORIGIN: &str = "https://tauri.localhost";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamMeta {
    pub video_id: String,
    pub stream_url: String,
    pub title: String,
    pub author: String,
    pub duration_sec: u64,
    pub size_bytes: u64,
    pub mime_type: String,
    pub codec: String,
    pub itag: u64,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u16>,
    pub loudness_db: Option<f32>,
    pub client: &'static str,
}

#[derive(Clone, Debug)]
struct Resolved {
    url: String,
    meta: StreamMeta,
    prefer_opus: bool,
    resolved_at: Instant,
}

#[derive(Clone)]
pub struct DirectStream {
    client: Client,
    visitor: Arc<Mutex<Option<(String, Instant)>>>,
    cache: Arc<Mutex<HashMap<String, Resolved>>>,
}

pub fn valid_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn allowed_redirect_host(host: &str) -> bool {
    matches!(host, "music.youtube.com" | "www.youtube.com") || host.ends_with(".googlevideo.com")
}

fn valid_media_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw) else {
        return false;
    };
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && url
            .domain()
            .is_some_and(|host| host.ends_with(".googlevideo.com"))
        && url.path() == "/videoplayback"
}

fn needs_account(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.contains("login_required")
        || lower.contains("sign in to confirm")
        || lower.contains("confirm your age")
        || lower.contains("age-restricted")
        || lower.contains("inappropriate for some users")
        || lower.contains("premium")
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let after = text.split_once(start)?.1;
    Some(after.split_once(end)?.0)
}

fn extract_visitor_data(headers: &header::HeaderMap, html: &str) -> Option<String> {
    let cookie = headers.get_all(header::SET_COOKIE).iter().find_map(|val| {
        let s = val.to_str().ok()?;
        let v = s.strip_prefix("__Secure-YEC=")?.split(';').next()?;
        (!v.is_empty()).then(|| v.to_owned())
    });
    cookie
        .or_else(|| {
            between(html, "\"VISITOR_DATA\":\"", "\"")
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        })
        .or_else(|| {
            between(html, "\"visitorData\":\"", "\"")
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        })
}

fn loudness(resp: &Value, format: &Value) -> Option<f32> {
    format["loudnessDb"].as_f64().map(|v| v as f32).or_else(|| {
        let a = &resp["playerConfig"]["audioConfig"];
        let track = a["trackAbsoluteLoudnessLkfs"]
            .as_f64()
            .or_else(|| a["perceptualLoudnessDb"].as_f64())?;
        Some((track - a["loudnessTargetLkfs"].as_f64().unwrap_or(-14.0)) as f32)
    })
}

fn select_audio_format(
    resp: &Value,
    video_id: &str,
    prefer_opus: bool,
) -> Result<Resolved, String> {
    let status = &resp["playabilityStatus"];
    if status["status"] != "OK" {
        let code = status["status"].as_str().unwrap_or("UNPLAYABLE");
        let reason = status["reason"].as_str().unwrap_or("no reason given");
        return Err(format!("{code}: {reason}"));
    }

    let formats = resp["streamingData"]["adaptiveFormats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let itags: &[u64] = if prefer_opus {
        &[251, 140, 139]
    } else {
        &[140, 139, 251]
    };

    for &itag in itags {
        let Some(f) = formats.iter().find(|f| f["itag"].as_u64() == Some(itag)) else {
            continue;
        };
        let Some(url) = f["url"].as_str() else {
            continue;
        };
        if !valid_media_url(url) {
            continue;
        }
        let Some(size_bytes) = f["contentLength"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
        else {
            continue;
        };
        if size_bytes == 0 {
            continue;
        }

        let is_opus = itag == 251;
        let duration_ms = f["approxDurationMs"]
            .as_str()
            .and_then(|d| d.parse::<u64>().ok())
            .unwrap_or(0);
        let duration_sec = if duration_ms > 0 {
            (duration_ms + 500) / 1000
        } else {
            resp["videoDetails"]["lengthSeconds"]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let bitrate_kbps = f["averageBitrate"]
            .as_u64()
            .or_else(|| f["bitrate"].as_u64())
            .map(|b| (b / 1000) as u32)
            .filter(|&k| k > 0);
        let sample_rate_hz = f["audioSampleRate"]
            .as_str()
            .and_then(|s| s.parse::<u32>().ok())
            .or_else(|| f["audioSampleRate"].as_u64().map(|n| n as u32));
        let channels = f["audioChannels"].as_u64().map(|n| n as u16);

        return Ok(Resolved {
            url: url.to_owned(),
            meta: StreamMeta {
                video_id: video_id.to_owned(),
                stream_url: if prefer_opus {
                    format!("https://stream.localhost/{video_id}")
                } else {
                    format!("https://stream.localhost/{video_id}?codec=aac")
                },
                title: resp["videoDetails"]["title"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                author: resp["videoDetails"]["author"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                duration_sec,
                size_bytes,
                mime_type: if is_opus { "audio/webm" } else { "audio/mp4" }.to_owned(),
                codec: if is_opus { "Opus" } else { "AAC" }.to_owned(),
                itag,
                bitrate_kbps,
                sample_rate_hz,
                channels,
                loudness_db: loudness(resp, f),
                client: "VISIONOS",
            },
            prefer_opus,
            resolved_at: Instant::now(),
        });
    }

    Err("No direct audio stream available in player response".to_owned())
}

fn url_with_range(base: &str, start: u64, end: u64) -> String {
    let range_val = format!("range={start}-{end}");
    if let Some((path, query)) = base.split_once('?') {
        let mut kept: Vec<&str> = query
            .split('&')
            .filter(|part| !part.is_empty() && !part.starts_with("range="))
            .collect();
        kept.push(&range_val);
        format!("{path}?{}", kept.join("&"))
    } else {
        format!("{base}?{range_val}")
    }
}

fn parse_range(range: &str, total: u64, max_chunk: u64) -> Option<(u64, u64)> {
    let last = total.checked_sub(1)?;
    let spec = range.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (a, b) = spec.split_once('-')?;
    let start = if a.is_empty() {
        let suffix: u64 = b.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        total.saturating_sub(suffix)
    } else {
        a.parse().ok()?
    };
    let end = if b.is_empty() || a.is_empty() {
        last
    } else {
        last.min(b.parse().ok()?)
    };
    if start > end || start >= total {
        return None;
    }
    Some((
        start,
        end.min(start.saturating_add(max_chunk.saturating_sub(1))),
    ))
}

fn cors_builder() -> tauri::http::response::Builder {
    Response::builder()
        .header("Access-Control-Allow-Origin", ALLOWED_ORIGIN)
        .header("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS")
        .header("Access-Control-Allow-Headers", "Range")
        .header(
            "Access-Control-Expose-Headers",
            "Content-Range, Content-Length, Accept-Ranges",
        )
        .header("X-Content-Type-Options", "nosniff")
}

fn empty_response(status: u16) -> Response<Vec<u8>> {
    cors_builder().status(status).body(Vec::new()).unwrap()
}

impl DirectStream {
    pub fn new() -> Result<Self, reqwest::Error> {
        let policy = redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 5 {
                return attempt.stop();
            }
            let url = attempt.url();
            if url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && url.domain().is_some_and(allowed_redirect_host)
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let client = Client::builder()
            .redirect(policy)
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .build()?;
        Ok(Self {
            client,
            visitor: Arc::new(Mutex::new(None)),
            cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    async fn visitor_data(&self, fresh: bool) -> Result<String, String> {
        let mut slot = self.visitor.lock().await;
        if !fresh {
            if let Some((vd, at)) = slot.as_ref() {
                if at.elapsed() < VISITOR_TTL {
                    return Ok(vd.clone());
                }
            }
        }
        let resp = self
            .client
            .get(MUSIC_ORIGIN)
            .header(header::USER_AGENT, WEB_UA)
            .header(header::COOKIE, CONSENT_COOKIE)
            .send()
            .await
            .map_err(|_| "Could not reach YouTube Music".to_owned())?;
        if !resp.status().is_success() {
            return Err(format!(
                "YouTube Music returned HTTP {}",
                resp.status().as_u16()
            ));
        }
        let headers = resp.headers().clone();
        let html = resp
            .text()
            .await
            .map_err(|_| "Could not read YouTube Music response".to_owned())?;
        let vd = extract_visitor_data(&headers, &html)
            .ok_or_else(|| "Could not obtain YouTube visitor ID".to_owned())?;
        *slot = Some((vd.clone(), Instant::now()));
        Ok(vd)
    }

    async fn player_call(
        &self,
        video_id: &str,
        visitor_data: &str,
        prefer_opus: bool,
    ) -> Result<Resolved, String> {
        let body = json!({
            "context": {
                "client": {
                    "clientName": "VISIONOS",
                    "clientVersion": VISIONOS_VERSION,
                    "deviceMake": "Apple",
                    "deviceModel": "RealityDevice17,1",
                    "userAgent": VISIONOS_UA,
                    "osName": "visionOS",
                    "osVersion": "26.5.23O471",
                    "hl": "en",
                    "gl": "US",
                    "visitorData": visitor_data,
                }
            },
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true,
        });
        let payload = serde_json::to_vec(&body).map_err(|_| "Invalid player payload".to_owned())?;
        let resp = self
            .client
            .post(PLAYER_URL)
            .header(header::USER_AGENT, VISIONOS_UA)
            .header(header::CONTENT_TYPE, "application/json")
            .header("X-YouTube-Client-Name", "101")
            .header("X-YouTube-Client-Version", VISIONOS_VERSION)
            .header("X-Goog-Visitor-Id", visitor_data)
            .header(header::ORIGIN, YOUTUBE_ORIGIN)
            .body(payload)
            .send()
            .await
            .map_err(|_| "Could not connect to YouTube player".to_owned())?;
        if !resp.status().is_success() {
            return Err(format!(
                "YouTube player returned HTTP {}",
                resp.status().as_u16()
            ));
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|_| "Interrupted player response".to_owned())?;
        let json: Value =
            serde_json::from_slice(&bytes).map_err(|_| "Invalid player response".to_owned())?;
        select_audio_format(&json, video_id, prefer_opus)
    }

    async fn resolve_inner(
        &self,
        video_id: &str,
        force_fresh: bool,
        prefer_opus: bool,
    ) -> Result<Resolved, String> {
        if !valid_video_id(video_id) {
            return Err("Invalid video ID".to_owned());
        }
        if !force_fresh {
            let cache = self.cache.lock().await;
            if let Some(entry) = cache.get(video_id) {
                if entry.resolved_at.elapsed() < STREAM_TTL && entry.prefer_opus == prefer_opus {
                    return Ok(entry.clone());
                }
            }
        }
        let vd = self.visitor_data(false).await?;
        let resolved = match self.player_call(video_id, &vd, prefer_opus).await {
            Ok(r) => r,
            Err(err) if needs_account(&err) => return Err(err),
            Err(_) => {
                // Retry once with a fresh visitor ID (mirrors BitChord-PC-Custom backend.rs).
                let vd = self.visitor_data(true).await?;
                self.player_call(video_id, &vd, prefer_opus).await?
            }
        };
        let mut cache = self.cache.lock().await;
        if cache.len() >= MAX_CACHED_STREAMS && !cache.contains_key(video_id) {
            if let Some(oldest) = cache
                .iter()
                .min_by_key(|(_, v)| v.resolved_at)
                .map(|(k, _)| k.clone())
            {
                cache.remove(&oldest);
            }
        }
        cache.insert(video_id.to_owned(), resolved.clone());
        Ok(resolved)
    }

    pub async fn resolve(&self, video_id: &str, prefer_opus: bool) -> Result<StreamMeta, String> {
        self.resolve_inner(video_id, false, prefer_opus)
            .await
            .map(|r| r.meta)
    }

    async fn fetch_range(&self, url: &str, start: u64, end: u64) -> Result<Vec<u8>, StatusCode> {
        let expect = (end - start + 1) as usize;
        let ranged = url_with_range(url, start, end);
        let mut resp = self
            .client
            .get(ranged)
            .header(header::USER_AGENT, VISIONOS_UA)
            .send()
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        let status = resp.status();
        if !status.is_success() {
            return Err(status);
        }
        let mut out = Vec::with_capacity(expect);
        while let Some(chunk) = resp.chunk().await.map_err(|_| StatusCode::BAD_GATEWAY)? {
            if out.len().saturating_add(chunk.len()) > expect.saturating_add(4096) {
                return Err(StatusCode::BAD_GATEWAY);
            }
            out.extend_from_slice(&chunk);
        }
        if out.is_empty() {
            return Err(StatusCode::BAD_GATEWAY);
        }
        Ok(out)
    }

    async fn fetch_with_refresh(
        &self,
        video_id: &str,
        mut resolved: Resolved,
        start: u64,
        end: u64,
    ) -> Result<(Resolved, Vec<u8>), StatusCode> {
        let mut refreshes = 0;
        loop {
            match self.fetch_range(&resolved.url, start, end).await {
                Ok(bytes) => return Ok((resolved, bytes)),
                Err(StatusCode::FORBIDDEN) if refreshes < MAX_REFRESHES => {
                    refreshes += 1;
                    let prefer_opus = resolved.prefer_opus;
                    resolved = self
                        .resolve_inner(video_id, true, prefer_opus)
                        .await
                        .map_err(|_| StatusCode::FORBIDDEN)?;
                }
                Err(code) => return Err(code),
            }
        }
    }

    pub async fn serve(&self, req: Request<Vec<u8>>) -> Response<Vec<u8>> {
        match req.method().as_str() {
            "OPTIONS" => return empty_response(204),
            "GET" | "HEAD" => {}
            _ => return empty_response(405),
        }

        let video_id = req.uri().path().strip_prefix('/').unwrap_or("");
        if !valid_video_id(video_id) {
            return empty_response(404);
        }

        let prefer_opus = !req
            .uri()
            .query()
            .is_some_and(|q| q.split('&').any(|pair| pair == "codec=aac"));
        let Ok(resolved) = self.resolve_inner(video_id, false, prefer_opus).await else {
            return empty_response(502);
        };
        let total = resolved.meta.size_bytes;
        let mime = resolved.meta.mime_type.clone();

        if req.method() == "HEAD" {
            return cors_builder()
                .status(200)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Content-Length", total)
                .body(Vec::new())
                .unwrap();
        }

        if let Some(range_header) = req.headers().get("range").and_then(|v| v.to_str().ok()) {
            let Some((start, end)) = parse_range(range_header, total, RANGE_CHUNK) else {
                return cors_builder()
                    .status(416)
                    .header("Content-Type", mime)
                    .header("Content-Range", format!("bytes */{total}"))
                    .body(Vec::new())
                    .unwrap();
            };
            match self
                .fetch_with_refresh(video_id, resolved, start, end)
                .await
            {
                Ok((_, bytes)) => {
                    let actual_end = start.saturating_add(bytes.len() as u64).saturating_sub(1);
                    cors_builder()
                        .status(206)
                        .header("Content-Type", mime)
                        .header("Accept-Ranges", "bytes")
                        .header(
                            "Content-Range",
                            format!("bytes {start}-{actual_end}/{total}"),
                        )
                        .header("Content-Length", bytes.len())
                        .body(bytes)
                        .unwrap()
                }
                Err(code) => empty_response(code.as_u16()),
            }
        } else {
            if total > MAX_FULL_BYTES {
                // Avoid buffering excessively large streams into memory for non-range GETs.
                let end = total.min(RANGE_CHUNK).saturating_sub(1);
                return match self.fetch_with_refresh(video_id, resolved, 0, end).await {
                    Ok((_, bytes)) => {
                        let actual_end = bytes.len().saturating_sub(1) as u64;
                        cors_builder()
                            .status(206)
                            .header("Content-Type", mime)
                            .header("Accept-Ranges", "bytes")
                            .header("Content-Range", format!("bytes 0-{actual_end}/{total}"))
                            .header("Content-Length", bytes.len())
                            .body(bytes)
                            .unwrap()
                    }
                    Err(code) => empty_response(code.as_u16()),
                };
            }
            let mut full = Vec::with_capacity(total as usize);
            let mut current = resolved;
            let mut offset = 0u64;
            while offset < total {
                let end = (offset + RANGE_CHUNK - 1).min(total - 1);
                match self
                    .fetch_with_refresh(video_id, current, offset, end)
                    .await
                {
                    Ok((next, bytes)) => {
                        current = next;
                        offset = offset.saturating_add(bytes.len() as u64);
                        full.extend_from_slice(&bytes);
                    }
                    Err(code) => return empty_response(code.as_u16()),
                }
            }
            cors_builder()
                .status(200)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Content-Length", full.len())
                .body(full)
                .unwrap()
        }
    }
}

#[tauri::command]
pub async fn stream_v1(
    service: tauri::State<'_, DirectStream>,
    video_id: String,
    prefer_opus: Option<bool>,
) -> Result<StreamMeta, String> {
    service
        .resolve(&video_id, prefer_opus.unwrap_or(true))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_video_ids_and_media_urls() {
        assert!(valid_video_id("abc_DEF-123"));
        assert!(!valid_video_id("short"));
        assert!(!valid_video_id("../abcdefgh"));
        assert!(!valid_video_id("https://bad"));

        assert!(valid_media_url(
            "https://rr1---sn-abc.googlevideo.com/videoplayback?itag=251"
        ));
        for bad in [
            "http://rr1.googlevideo.com/videoplayback",
            "https://rr1.googlevideo.com:8443/videoplayback",
            "https://user@rr1.googlevideo.com/videoplayback",
            "https://notgooglevideo.com/videoplayback",
            "https://rr1.googlevideo.com.evil.test/videoplayback",
            "https://rr1.googlevideo.com/other",
        ] {
            assert!(!valid_media_url(bad), "expected reject for {bad}");
        }
    }

    #[test]
    fn extracts_visitor_data_from_cookie_or_html() {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::SET_COOKIE,
            "__Secure-YEC=CgtCOOKIE123%3D; Domain=.youtube.com; Path=/"
                .parse()
                .unwrap(),
        );
        assert_eq!(
            extract_visitor_data(&headers, r#"{"VISITOR_DATA":"HTML456"}"#).as_deref(),
            Some("CgtCOOKIE123%3D")
        );
        assert_eq!(
            extract_visitor_data(
                &header::HeaderMap::new(),
                r#"ytcfg.set({"VISITOR_DATA":"HTML456","INNERTUBE_CONTEXT_GL":"US"})"#
            )
            .as_deref(),
            Some("HTML456")
        );
        assert_eq!(
            extract_visitor_data(&header::HeaderMap::new(), r#"{"visitorData":"ALT789"}"#)
                .as_deref(),
            Some("ALT789")
        );
    }

    #[test]
    fn selects_opus_then_aac_from_visionos_response() {
        let resp = json!({
            "playabilityStatus": { "status": "OK" },
            "videoDetails": { "title": "Track", "author": "Artist", "lengthSeconds": "200" },
            "playerConfig": { "audioConfig": { "trackAbsoluteLoudnessLkfs": -11.5, "loudnessTargetLkfs": -14.0 } },
            "streamingData": {
                "adaptiveFormats": [
                    {
                        "itag": 140,
                        "url": "https://rr2.googlevideo.com/videoplayback?itag=140",
                        "contentLength": "3200000",
                        "approxDurationMs": "200000",
                        "bitrate": 128000,
                        "audioSampleRate": "44100",
                        "audioChannels": 2
                    },
                    {
                        "itag": 251,
                        "url": "https://rr2.googlevideo.com/videoplayback?itag=251",
                        "contentLength": "3400000",
                        "approxDurationMs": "200100",
                        "averageBitrate": 135000,
                        "loudnessDb": 1.2,
                        "audioSampleRate": "48000",
                        "audioChannels": 2
                    }
                ]
            }
        });
        let opus = select_audio_format(&resp, "abc_DEF-123", true).unwrap();
        assert_eq!(opus.meta.itag, 251);
        assert_eq!(opus.meta.codec, "Opus");
        assert_eq!(opus.meta.mime_type, "audio/webm");
        assert_eq!(opus.meta.stream_url, "https://stream.localhost/abc_DEF-123");
        assert_eq!(opus.meta.bitrate_kbps, Some(135));
        assert_eq!(opus.meta.sample_rate_hz, Some(48000));
        assert_eq!(opus.meta.loudness_db, Some(1.2));

        let aac = select_audio_format(&resp, "abc_DEF-123", false).unwrap();
        assert_eq!(aac.meta.itag, 140);
        assert_eq!(aac.meta.codec, "AAC");
        assert_eq!(aac.meta.mime_type, "audio/mp4");
        assert_eq!(
            aac.meta.stream_url,
            "https://stream.localhost/abc_DEF-123?codec=aac"
        );
        assert_eq!(aac.meta.loudness_db, Some(2.5));
    }

    #[test]
    fn rewrites_range_query_and_parses_bounds() {
        assert_eq!(
            url_with_range(
                "https://rr1.googlevideo.com/videoplayback?itag=251&range=0-10&sig=abc",
                100,
                200
            ),
            "https://rr1.googlevideo.com/videoplayback?itag=251&sig=abc&range=100-200"
        );
        assert_eq!(parse_range("bytes=0-", 1000, 512), Some((0, 511)));
        assert_eq!(parse_range("bytes=500-999", 1000, 512), Some((500, 999)));
        assert_eq!(parse_range("bytes=-100", 1000, 512), Some((900, 999)));
        assert_eq!(parse_range("bytes=1000-", 1000, 512), None);
        assert_eq!(parse_range("bytes=0-1,2-3", 1000, 512), None);
        assert_eq!(parse_range("bytes=-0", 1000, 512), None);
    }

    #[test]
    fn classifies_account_gated_errors() {
        assert!(needs_account("LOGIN_REQUIRED: Sign in to confirm your age"));
        assert!(needs_account(
            "UNPLAYABLE: This track requires YouTube Music Premium"
        ));
        assert!(!needs_account("UNPLAYABLE: Video unavailable"));
    }
}
