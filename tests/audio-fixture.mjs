// A real, short PCM wave for the test runner only. Never bundled.
export function wave() {
  const rate = 22050;
  const data = Buffer.alloc(rate * 2 * 12);
  for (let i = 0; i < data.length / 2; i++) {
    data.writeInt16LE(Math.round(1000 * Math.sin(2 * Math.PI * 440 * i / rate)), i * 2);
  }
  const header = Buffer.alloc(44);
  header.write('RIFF');
  header.writeUInt32LE(36 + data.length, 4);
  header.write('WAVEfmt ', 8);
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20);
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(rate, 24);
  header.writeUInt32LE(rate * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write('data', 36);
  header.writeUInt32LE(data.length, 40);
  return Buffer.concat([header, data]);
}

export async function verifyPlayback(page) {
  await page.evaluate(() => {
    // Observe the real player deck, including the browser's play promise.
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (...args) {
      if (this.src.startsWith('https://song.localhost/')) window.testAudio = this;
      return play.apply(this, args);
    };
  });
  const button = page.getByRole('button', { name: 'Play Playback Check', exact: true });
  await button.first().click({ timeout: 20000 });
  await page.waitForFunction(() => window.testAudio?.currentTime > 0.35 && !window.testAudio.paused, null, { timeout: 15000 });
  await page.getByRole('button', { name: 'Pause Playback Check', exact: true }).first().click();
  await page.waitForFunction(() => window.testAudio.paused, null, { timeout: 5000 });
}
