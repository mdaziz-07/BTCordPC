// Report status codes and fixed categories only, never URLs, headers or raw responses.
export async function observe(page) {
  const codes = new Set();
  page.on('console', message => {
    const text = message.text();
    for (const [pattern, code] of [
      [/unsafe-eval|evaluat.*Content Security Policy/i, 'CSP_EVAL'],
      [/InnerTube failed to start/, 'SESSION_ERROR'],
      [/sign in to confirm|LOGIN_REQUIRED/i, 'LOGIN_REQUIRED'],
      [/not available|unavailable in your country/i, 'UNAVAILABLE'],
      [/streaming failed/, 'STREAM_ERROR'],
      [/load failed/, 'LOAD_FAILED'],
      [/^media-status: (OK|LOGIN_REQUIRED|UNPLAYABLE|ERROR|OTHER|[0-9]{3})$/, text],
    ]) {
      if (!pattern.test(text) || codes.has(code)) continue;
      codes.add(code);
      console.log('::notice::' + code);
    }
  });
  await page.evaluate(() => {
    const send = window.fetch;
    window.fetch = async function(input, init) {
      const response = await send.call(this, input, init);
      if (response.url && new URL(response.url).pathname === '/youtubei/v1/player') {
        console.log('media-status: ' + response.status);
        const payload = await response.clone().json().catch(() => null);
        const code = payload?.playabilityStatus?.status;
        console.log('media-status: ' + (['OK', 'LOGIN_REQUIRED', 'UNPLAYABLE', 'ERROR'].includes(code) ? code : 'OTHER'));
      }
      return response;
    };
  });
}
