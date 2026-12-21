export const Wood = 0x724524,
  Oak = 0x925a30,
  Dark = 0x4d3023,
  Plaster = 0xf5ddb0,
  Stone = 0xb6aea1,
  Cream = 0xf8e2b9,
  Shale = 0x465b73,
  Clay = 0xb94f25,
  Gold = 0xe7a542,
  Metal = 0x66696c,
  Ink = 0x2a2424,
  Bark = 0x523421,
  Leaf = 0x51752a,
  Straw = 0xe3aa45
export const banner = (side: number) => (side ? 0xa0262c : 0x155482)
export function tint(c: number, f: number) {
  const r = Math.min(255, ((c >> 16) & 255) * f),
    g = Math.min(255, ((c >> 8) & 255) * f),
    b = Math.min(255, (c & 255) * f)
  return (r << 16) | (g << 8) | b
}
