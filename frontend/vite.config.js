import react from '@vitejs/plugin-react'

export default ({ command }) => ({
  publicDir: command === 'serve' ? 'development' : 'public',
  plugins: [react()],
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    cors: false,
  },
  build: { assetsInlineLimit: 0 },
  test: { environment: 'jsdom' },
})
