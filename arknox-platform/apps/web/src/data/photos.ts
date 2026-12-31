import type { ImageMetadata } from 'astro';

type Variant = { width: number; src: string; height: number };

export interface PhotoData {
  src: string;
  width: number;
  height: number;
  avif: string;
  webp: string;
}

const files = import.meta.glob<ImageMetadata>('../assets/photos/*.{avif,webp}', { eager: true, import: 'default' });
const found = new Map<string, { avif: Variant[]; webp: Variant[] }>();
for (const [path, meta] of Object.entries(files)) {
  const match = path.match(/\/([^/]+)-(\d+)\.(avif|webp)$/);
  if (!match) continue;
  const entry = found.get(match[1]) ?? { avif: [], webp: [] };
  entry[match[3] as 'avif' | 'webp'].push({ width: Number(match[2]), src: meta.src, height: meta.height });
  found.set(match[1], entry);
}

const set = (list: Variant[]) => [...list].sort((a, b) => a.width - b.width).map((item) => `${item.src} ${item.width}w`).join(', ');

export const photo = (name: string): PhotoData => {
  const entry = found.get(name);
  const largest = entry && [...entry.webp].sort((a, b) => b.width - a.width)[0];
  if (!entry || !largest) throw new Error(`Unknown photo: ${name}`);
  return { src: largest.src, width: largest.width, height: largest.height, avif: set(entry.avif), webp: set(entry.webp) };
};
