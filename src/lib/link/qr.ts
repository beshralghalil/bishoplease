import encodeQR from 'qr';

const START = 'bishoplease:';

/** What a phone needs to connect, as text for a QR code. */
export const writeLink = (code: string, address: string) => `${START}${code}@${address}`;

/** `undefined` for the QR code of something else. */
export function readLink(text: string): { code: string; address: string } | undefined {
  if (!text.startsWith(START)) return;
  const [code, address] = text.slice(START.length).split('@');
  return code && address ? { code, address } : undefined;
}

/** The dark squares as the path of an SVG, with the empty edge that cameras need. */
export function drawQr(text: string): { size: number; path: string } {
  const rows = encodeQR(text, 'raw', { border: 4 });
  const path = rows.flatMap((row, y) =>
    row.map((isDark, x) => (isDark ? `M${x} ${y}h1v1h-1z` : '')),
  );
  return { size: rows.length, path: path.join('') };
}
