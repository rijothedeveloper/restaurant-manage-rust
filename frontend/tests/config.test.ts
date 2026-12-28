import { afterEach, expect, test, vi } from 'vitest'
import { apiOrigin } from '../src/api'

const invalid = [
  'https://example.com/', 'https://example.com/path', 'https://user:pass@example.com',
  'https://example.com?x', 'https://example.com#x', 'https://example.com:443',
  'HTTPS://example.com', ' https://example.com', 'http://localhost:5173',
  'http://127.0.0.1.example.com', 'http://127.1', 'http://example.com', 'file:///tmp',
  'javascript:alert(1)', '<img src=x>', '', '*', 'null', null, 42, ['self'], { origin: 'self' },
]

test('accepts only the own-origin marker or a canonical approved origin', () => {
  expect(apiOrigin('self')).toBe('')
  for (const value of ['https://example.com', 'https://example.com:8443', 'http://127.0.0.1', 'http://127.0.0.1:8080']) {
    expect(apiOrigin(value)).toBe(value)
  }
  for (const value of invalid) expect(apiOrigin(value)).toBeNull()
})

afterEach(() => {
  vi.unstubAllGlobals()
  document.body.replaceChildren()
  vi.resetModules()
})

async function start(config: Response) {
  history.replaceState(null, '', '/o/all-hours')
  const root = document.createElement('div')
  root.id = 'root'
  document.body.append(root)
  const request = vi.fn<typeof fetch>().mockResolvedValueOnce(config)
    .mockImplementation(async () => new Response(null, { status: 503 }))
  vi.stubGlobal('fetch', request)
  await import('../src/main')
  await vi.waitFor(() => expect(root.textContent).toContain('We cannot reach'))
  expect(root.querySelector('img')).toBeNull()
  return request.mock.calls.map(([url]) => url)
}

test.each(['self', 'http://127.0.0.1:8080', 'https://example.com'])('loads configuration before the two reads for %s', async value => {
  const profile = (value === 'self' ? '' : value) + '/api/v1/o/all-hours'
  expect(await start(Response.json(value))).toEqual(['/assets/config.json', profile, profile + '/menu'])
})

const invalidResponses = [new Response(null, { status: 404 }), new Response('{'), ...invalid.map(v => Response.json(v))]
test.each(invalidResponses)('fails closed on missing or malformed configuration %$', async response => {
  expect(await start(response)).toEqual(['/assets/config.json'])
})
