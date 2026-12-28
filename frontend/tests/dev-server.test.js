import { expect, test } from 'vitest'
import configure from '../vite.config.js'

test('serves only on loopback without a proxy or CORS grants', () => {
  const config = configure({ command: 'serve' })
  expect(config.publicDir).toBe('development')
  expect(configure({ command: 'build' }).publicDir).toBe('public')
  expect(config.server).toStrictEqual({
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    cors: false,
  })
  expect(config.clearScreen).toBe(false)
})
