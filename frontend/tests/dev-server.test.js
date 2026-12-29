import { Buffer } from 'node:buffer'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { afterEach, expect, test, vi } from 'vitest'
import configure from '../vite.config.js'

const home = mkdtempSync(tmpdir() + '/vite-home-')
afterEach(() => {
  vi.unstubAllEnvs()
  rmSync(home, { recursive: true, force: true })
})

test('serves only on loopback without a proxy or CORS grants', () => {
  vi.stubEnv('HOME', home)
  vi.stubEnv('VITEST', undefined)
  const dir = home + '/.config/logicshades/dev-tls'
  mkdirSync(dir, { recursive: true })
  writeFileSync(dir + '/order.logicshades.test.pem', 'test cert')
  writeFileSync(dir + '/order.logicshades.test-key.pem', 'test key')
  const config = configure({ command: 'serve' })
  expect(config.publicDir).toBe('development')
  expect(configure({ command: 'build' }).publicDir).toBe('public')
  expect(config.server).toStrictEqual({
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    cors: false,
    allowedHosts: ['order.logicshades.test'],
    https: { cert: Buffer.from('test cert'), key: Buffer.from('test key') },
  })
  expect(config.clearScreen).toBe(false)
})

test('tests, builds and previews need no certificates', () => {
  vi.stubEnv('HOME', home)
  const expected = {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    cors: false,
    allowedHosts: ['order.logicshades.test'],
  }
  expect(configure({ command: 'serve' }).server).toStrictEqual(expected)
  vi.stubEnv('VITEST', undefined)
  expect(configure({ command: 'build' }).server).toStrictEqual(expected)
  expect(configure({ command: 'serve', isPreview: true }).server).toStrictEqual(expected)
})
