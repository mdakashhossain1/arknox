import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Same origin as the API, as in production, so no CORS and the session cookie stays SameSite.
export default defineConfig({
  plugins: [react()],
  server: { proxy: { '/api': 'http://127.0.0.1:5150' } },
})
