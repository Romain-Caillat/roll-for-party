import { useEffect, useRef } from 'react'

/**
 * Follow live topics (`session:ABCD`, `evening:WXYZ`) and call `onChange`
 * whenever one of them moves. The channel only says "changed": the caller
 * refetches its own view over HTTP
 * ([Realtime sessions](../../../docs/platform/server/realtime-sessions.md)).
 *
 * `onChange` also fires after every reconnection, since signals sent while
 * the socket was down are lost.
 */
export function useLive(topics: string[], onChange: () => void) {
  const callback = useRef(onChange)
  useEffect(() => {
    callback.current = onChange
  })
  const key = topics.filter(Boolean).join(',')

  useEffect(() => {
    if (!key || typeof WebSocket === 'undefined') return
    let socket: WebSocket | null = null
    let closed = false
    let retry = 0
    let timer: ReturnType<typeof setTimeout> | undefined
    let ping: ReturnType<typeof setInterval> | undefined

    const connect = () => {
      const scheme = location.protocol === 'https:' ? 'wss' : 'ws'
      socket = new WebSocket(`${scheme}://${location.host}/api/live?topics=${encodeURIComponent(key)}`)
      socket.onmessage = (event) => {
        const type = (JSON.parse(String(event.data)) as { type?: string }).type
        if (type === 'ready' || type === 'changed' || type === 'resync') {
          retry = 0
          callback.current()
        }
      }
      socket.onclose = () => {
        clearInterval(ping)
        if (closed) return
        // 0.5 s, 1 s, 2 s… capped at 10 s.
        timer = setTimeout(connect, Math.min(10_000, 500 * 2 ** retry++))
      }
      // The server drops a socket silent for 60 s.
      ping = setInterval(() => socket?.readyState === WebSocket.OPEN && socket.send('ping'), 25_000)
    }
    connect()
    return () => {
      closed = true
      clearTimeout(timer)
      clearInterval(ping)
      socket?.close()
    }
  }, [key])
}
