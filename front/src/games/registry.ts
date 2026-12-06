import type { ComponentType } from 'react'
import type { Named, Session } from '@/lib/types'
import { puissance4 } from './puissance4'

/** What a game screen receives: the session as this viewer sees it. */
export interface BoardProps {
  session: Session
  /** Send one action; rejects with an `ApiError` the board may show. */
  act: (action: unknown) => Promise<void>
}

/** Host settings, controlled: used in a session lobby and at an evening launch. */
export interface SettingsProps {
  value: unknown
  onChange: (settings: unknown) => void
}

/** The front half of a game module ([Game modules](../../../docs/platform/server/game-modules.md)). */
export interface GameModule {
  Board: ComponentType<BoardProps>
  /** The TV projection (`tv_view`), public information only. */
  Tv: ComponentType<{ view: unknown; players: Named[] }>
  /** Host settings; absent when the game has none. */
  Settings?: ComponentType<SettingsProps>
}

export const gameModules: Record<string, GameModule> = { puissance4 }
