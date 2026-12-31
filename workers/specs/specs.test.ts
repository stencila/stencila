import { afterEach, expect, it, vi } from 'vitest'
import worker from './specs'

const origin = 'https://stencila.org'
const repo = 'https://raw.githubusercontent.com/stencila/stencila'

afterEach(() => vi.unstubAllGlobals())

it.each([
  [
    '/stencila-config.schema.json',
    '*/*',
    'main/json/stencila-config.schema.json',
    'application/schema+json',
  ],
  [
    '/v3.0.0-alpha.3/Article.schema.json',
    'application/ld+json',
    'v3.0.0-alpha.3/json/Article.schema.json',
    'application/schema+json',
  ],
  [
    '/v3.0.0-alpha.3/context.jsonld',
    '*/*',
    'v3.0.0-alpha.3/json/context.jsonld',
    'application/ld+json',
  ],
  [
    '/Article',
    'application/schema+json',
    'main/json/Article.schema.json',
    'application/schema+json',
  ],
  [
    '/Article',
    'application/ld+json',
    'main/json/Article.jsonld',
    'application/ld+json',
  ],
])('serves %s for %s', async (path, accept, file, contentType) => {
  const fetch = vi.fn().mockResolvedValue(new Response('{}'))
  vi.stubGlobal('fetch', fetch)
  const response = await worker.fetch(
    new Request(origin + path, { headers: { Accept: accept } }),
  )

  expect(fetch).toHaveBeenCalledWith(`${repo}/${file}`, { method: 'GET' })
  expect(response.status).toBe(200)
  expect(response.headers.get('Content-Type')).toBe(contentType)
  expect(response.headers.get('Access-Control-Allow-Origin')).toBe('*')
  expect(response.headers.get('Vary')).toBe('Accept')
  expect(await response.text()).toBe('{}')
})

it('preserves upstream errors for missing specs', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(new Response('Not Found', { status: 404 })),
  )
  const response = await worker.fetch(
    new Request(origin + '/Missing.schema.json'),
  )
  expect(response.status).toBe(404)
  expect(response.headers.get('Content-Type')).toBe(
    'text/plain; charset=utf-8',
  )
})

it('serves HEAD without a response body', async () => {
  const fetch = vi.fn().mockResolvedValue(new Response(null))
  vi.stubGlobal('fetch', fetch)
  const response = await worker.fetch(
    new Request(origin + '/context.jsonld', { method: 'HEAD' }),
  )
  expect(fetch).toHaveBeenCalledWith(`${repo}/main/json/context.jsonld`, {
    method: 'HEAD',
  })
  expect(response.body).toBeNull()
  expect(response.headers.get('Content-Type')).toBe('application/ld+json')
})

it('handles preflight and rejects unsupported methods locally', async () => {
  const fetch = vi.fn()
  vi.stubGlobal('fetch', fetch)
  const options = await worker.fetch(
    new Request(origin, { method: 'OPTIONS' }),
  )
  expect(options.status).toBe(204)
  expect(options.headers.get('Access-Control-Allow-Methods')).toBe(
    'GET,HEAD,OPTIONS',
  )
  const post = await worker.fetch(new Request(origin, { method: 'POST' }))
  expect(post.status).toBe(405)
  expect(fetch).not.toHaveBeenCalled()
})
