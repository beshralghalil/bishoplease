import encodeQR from 'qr';
import decodeQR from 'qr/decode.js';
import { expect, it } from 'vitest';
import { drawQr, readLink, writeLink } from './qr';

const LINK = { code: 'ABCD-EFGH-JKLM-NPQR', address: '192.168.1.20:17877' };

it('reads what it wrote', () => {
  expect(readLink(writeLink(LINK.code, LINK.address))).toEqual(LINK);
});

it('keeps games and syncing apart', () => {
  const text = writeLink('ABC-DEF', LINK.address, 'game');
  expect(readLink(text, 'game')).toEqual({ code: 'ABC-DEF', address: LINK.address });
  expect(readLink(text)).toBeUndefined();
  expect(readLink(writeLink(LINK.code, LINK.address), 'game')).toBeUndefined();
});

it('ignores the QR codes of other things', () => {
  for (const text of [
    '',
    'https://example.com/@me',
    'bishoplease:',
    'bishoplease:ABCD',
    'bishoplease:@a',
  ]) {
    expect(readLink(text), text).toBeUndefined();
  }
});

it('draws a QR code that can be read again', () => {
  const text = writeLink(LINK.code, LINK.address);
  const { size, path } = drawQr(text);
  const scale = 4;
  const width = size * scale;
  const data = new Uint8Array(width * width * 4).fill(255);
  for (const [, x, y] of path.matchAll(/M(\d+) (\d+)/g)) {
    for (let at = 0; at < scale * scale; at++) {
      const row = Number(y) * scale + Math.floor(at / scale);
      const pixel = (row * width + Number(x) * scale + (at % scale)) * 4;
      data.fill(0, pixel, pixel + 3);
    }
  }
  expect(decodeQR({ width, height: width, data })).toBe(text);
  expect(encodeQR(text, 'raw', { border: 4 })).toHaveLength(size);
});
