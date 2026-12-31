import { paraglideVitePlugin } from '@inlang/paraglide-js';
import tailwindcss from '@tailwindcss/vite';
import react from '@astrojs/react';
import { defineConfig } from 'astro/config';
import { devSheets } from './dev-sheets.mjs';

export default defineConfig({
  site: 'https://arknox.in',
  trailingSlash: 'never',
  build: { format: 'file', inlineStylesheets: 'never' },
  integrations: [devSheets, react()],
  vite: { plugins: [
      paraglideVitePlugin({ project: './project.inlang', outdir: './src/paraglide', strategy: ['url', 'baseLocale'], emitTsDeclarations: true }),
      tailwindcss(),
    ], build: { assetsInlineLimit: 0 },
    server: { proxy: process.env.ARKNOX_API_URL ? { '/api/v1/public': process.env.ARKNOX_API_URL } : {} } },
});
