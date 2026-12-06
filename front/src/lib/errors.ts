import type { TFunction } from 'i18next'
import i18n from 'i18next'
import { ApiError } from './api'

/**
 * The translated sentence for an API refusal: the game's own
 * (`games.<id>.errors.<code>`) first, then the platform's, else a generic one.
 */
export function errorText(t: TFunction, error: unknown, gameId?: string): string {
  const code = error instanceof ApiError ? error.code : 'unreachable'
  const keys = [gameId && `games.${gameId}.errors.${code}`, `errors.${code}`]
  const key = keys.find((k): k is string => !!k && i18n.exists(k))
  return key ? (t(key as never) as string) : t('errors.generic')
}

/** A game's translated name (`games.<id>.name`), else its id. */
export function gameName(t: TFunction, id: string): string {
  const key = `games.${id}.name`
  return i18n.exists(key) ? (t(key as never) as string) : id
}
