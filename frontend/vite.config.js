import { readFileSync } from 'node:fs'
import { env } from 'node:process'
import react from '@vitejs/plugin-react'

function https() {
  const base = env.HOME + '/.config/logicshades/dev-tls/order.logicshades.test'
  return { cert: readFileSync(base + '.pem'), key: readFileSync(base + '-key.pem') }
}

// The loopback URL printed by Vite doesn't match the certificate.
const developmentUrl = {
  name: 'development-url',
  configureServer(server) {
    const print = server.printUrls.bind(server)
    server.printUrls = () => {
      print()
      server.config.logger.info('Open https://order.logicshades.test:5173/o/all-hours')
    }
  },
}

export default ({ command, isPreview }) => ({
  publicDir: command === 'serve' ? 'development' : 'public',
  plugins: [react(), developmentUrl],
  clearScreen: false,
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    cors: false,
    allowedHosts: ['order.logicshades.test'],
    ...(command === 'serve' && !isPreview && !env.VITEST ? { https: https() } : {}),
  },
  build: { assetsInlineLimit: 0 },
  test: { environment: 'jsdom' },
})
