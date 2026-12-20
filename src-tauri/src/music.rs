//! Anonymous desktop transport. The WebView never chooses identity headers,
//! redirects, credentials, filesystem paths or an arbitrary network destination.
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{header, Client, Method, Url};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::Semaphore;

const MAX_BODY: usize = 2 * 1024 * 1024;
const MAX_RESPONSE: usize = 16 * 1024 * 1024;

pub struct Music {
    client: Client,
    slots: Semaphore,
}

impl Music {
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(25))
            .user_agent(concat!("BitChord/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            client,
            slots: Semaphore::new(8),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    url: String,
    method: String,
    range: Option<String>,
    body: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Route {
    Bootstrap,
    Catalog,
    Media,
}

fn destination(url: &Url, method: &str) -> Option<Route> {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let host = url.domain()?;
    let path = url.path();
    if host == "www.youtube.com"
        && method == "GET"
        && (matches!(path, "/sw.js_data" | "/iframe_api")
            || (path.starts_with("/s/player/")
                && path.ends_with("/base.js")
                && !path.contains('%')))
    {
        return Some(Route::Bootstrap);
    }
    if matches!(host, "www.youtube.com" | "music.youtube.com")
        && method == "POST"
        && matches!(
            path.strip_prefix("/youtubei/v1/")?,
            "browse"
                | "search"
                | "next"
                | "player"
                | "config"
                | "music/get_search_suggestions"
                | "navigation/resolve_url"
                | "get_transcript"
                | "music/get_queue"
        )
    {
        return Some(Route::Catalog);
    }
    if host.ends_with(".googlevideo.com")
        && path == "/videoplayback"
        && matches!(method, "GET" | "POST" | "HEAD")
    {
        return Some(Route::Media);
    }
    None
}

#[derive(Serialize)]
pub struct Reply {
    status: u16,
    headers: std::collections::BTreeMap<String, String>,
    body: String,
    binary: bool,
}

#[tauri::command]
pub async fn music_v1(
    service: tauri::State<'_, Music>,
    request: Request,
) -> Result<Reply, &'static str> {
    if request.url.len() > 32768 {
        return Err("Request URL too long");
    }
    let url = Url::parse(&request.url).map_err(|_| "Invalid music URL")?;
    let route = destination(&url, &request.method).ok_or("Unsupported music request")?;
    let method = Method::from_bytes(request.method.as_bytes()).map_err(|_| "Invalid method")?;
    let mut outgoing = service.client.request(method.clone(), url);
    if let Some(range) = request.range {
        if route != Route::Media
            || range.len() > 64
            || !range.starts_with("bytes=")
            || !range[6..].bytes().all(|b| b.is_ascii_digit() || b == b'-')
        {
            return Err("Invalid media range");
        }
        outgoing = outgoing.header(header::RANGE, range);
    }
    if let Some(body) = request.body {
        if method != Method::POST || body.len() > MAX_BODY {
            return Err("Invalid music request body");
        }
        if route == Route::Catalog {
            let json: serde_json::Value =
                serde_json::from_str(&body).map_err(|_| "Invalid JSON")?;
            if !json.is_object() {
                return Err("Invalid catalog payload");
            }
            outgoing = outgoing
                .header(header::CONTENT_TYPE, "application/json")
                .body(body);
        } else {
            outgoing = outgoing
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(STANDARD.decode(body).map_err(|_| "Invalid media body")?);
        }
    }
    let _slot = service
        .slots
        .try_acquire()
        .map_err(|_| "Too many music requests")?;
    let mut response = outgoing
        .send()
        .await
        .map_err(|_| "Could not connect to YouTube Music")?;
    let status = response.status();
    if status.is_redirection() {
        return Err("YouTube Music requires a redirect. Check service availability.");
    }
    let mut headers = std::collections::BTreeMap::new();
    for name in [
        "content-type",
        "content-length",
        "content-range",
        "accept-ranges",
    ] {
        if let Some(value) = response.headers().get(name).and_then(|v| v.to_str().ok()) {
            headers.insert(name.to_owned(), value.to_owned());
        }
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Interrupted music response")?
    {
        if chunk.len() > MAX_RESPONSE - bytes.len() {
            return Err("Music response exceeds limit");
        }
        bytes.extend_from_slice(&chunk);
    }
    let binary = route == Route::Media;
    let body = if binary {
        STANDARD.encode(bytes)
    } else {
        String::from_utf8(bytes).map_err(|_| "Invalid catalog encoding")?
    };
    Ok(Reply {
        status: status.as_u16(),
        headers,
        body,
        binary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_routes_are_method_and_host_specific() {
        for (method, url, expected) in [
            (
                "GET",
                "https://www.youtube.com/sw.js_data",
                Route::Bootstrap,
            ),
            (
                "POST",
                "https://music.youtube.com/youtubei/v1/browse?alt=json",
                Route::Catalog,
            ),
            (
                "POST",
                "https://www.youtube.com/youtubei/v1/search",
                Route::Catalog,
            ),
            (
                "GET",
                "https://rr1.googlevideo.com/videoplayback?id=x",
                Route::Media,
            ),
        ] {
            assert_eq!(
                destination(&Url::parse(url).unwrap(), method),
                Some(expected)
            );
        }
    }

    #[test]
    fn rejects_other_destinations_and_mutations() {
        for url in [
            "https://music.youtube.com:8080/youtubei/v1/search",
            "http://www.youtube.com/youtubei/v1/player",
            "https://music.youtube.com@localhost/youtubei/v1/browse",
            "https://www.youtube.com/youtubei/v1/like/like",
            "https://notgooglevideo.com/videoplayback",
            "https://www.youtube.com/s/player/%2e%2e%2f/base.js",
            "https://rr1.googlevideo.com.evil.example/videoplayback",
            "https://127.0.0.1/videoplayback",
            "file:///C:/windows/win.ini",
        ] {
            for method in ["GET", "POST"] {
                assert_eq!(destination(&Url::parse(url).unwrap(), method), None);
            }
        }
    }
}
