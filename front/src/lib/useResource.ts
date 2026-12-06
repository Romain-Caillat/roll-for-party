import { useCallback, useEffect, useState } from 'react'
import { api, ApiError } from './api'
import { useLive } from './live'

export interface Resource<T> {
  data: T | null
  error: ApiError | null
  reload: () => void
}

/**
 * `GET /api<path>`, refetched whenever one of `topics` changes on the
 * live channel. A refetch keeps the previous data on screen until the new
 * answer lands.
 */
export function useResource<T>(path: string | null, topics: string[] = []): Resource<T> {
  const [data, setData] = useState<T | null>(null)
  const [error, setError] = useState<ApiError | null>(null)
  const [tick, setTick] = useState(0)
  const reload = useCallback(() => setTick((n) => n + 1), [])

  useEffect(() => {
    if (path === null) return
    const controller = new AbortController()
    api<T>('GET', path, undefined, controller.signal).then(
      (value) => {
        setData(value)
        setError(null)
      },
      (e: unknown) => {
        if (e instanceof ApiError) setError(e)
      },
    )
    return () => controller.abort()
  }, [path, tick])

  useLive(topics, reload)
  return { data, error, reload }
}
