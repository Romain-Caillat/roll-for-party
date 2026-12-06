import { vi } from 'vitest'

/** A `fetch` stub answering `{ data }` per "METHOD /api/path" key. */
export function stubApi(routes: Record<string, unknown | ((body: unknown) => Response)>) {
  const fetchMock = vi.fn(async (url: string, init?: RequestInit) => {
    const key = `${init?.method ?? 'GET'} ${url}`
    const route = routes[key]
    if (route === undefined) {
      return new Response(JSON.stringify({ error: { code: 'sessionNotFound' } }), { status: 404 })
    }
    if (typeof route === 'function') return route(init?.body ? JSON.parse(String(init.body)) : undefined)
    return new Response(JSON.stringify({ data: route }), { status: 200 })
  })
  vi.stubGlobal('fetch', fetchMock)
  return fetchMock
}
