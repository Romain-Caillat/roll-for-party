/** Wire shapes of the platform API (back/src/api). */

export interface Me {
  id: string
  displayName: string
  currentEvening: string | null
  dev: boolean
}

export interface GameInfo {
  id: string
  minPlayers: number
  maxPlayers: number
  lobbyLayer: string | null
  scoreOrder: 'higherIsBetter' | 'lowerIsBetter' | null
}

export interface Named {
  id: string
  name: string
}

export interface GameResult {
  /** Players grouped by rank, best first. */
  ranking: Named[][]
  scores: Record<string, number>
}

export interface Session {
  code: string
  gameId: string
  status: 'lobby' | 'playing' | 'ended'
  hostId: string
  eveningCode: string | null
  nextCode: string | null
  settings: unknown
  players: Named[]
  you: { id: string; seated: boolean; host: boolean }
  /** The game's own projection for this viewer. */
  game: unknown
  result: GameResult | null
}

interface EveningMember extends Named {
  present: boolean
  points: number
}

export interface Evening {
  code: string
  hostId: string
  createdAt: string
  endedAt: string | null
  members: EveningMember[]
  games: { code: string; gameId: string; ranking: Named[][] }[]
  current: { code: string; gameId: string; status: Session['status'] } | null
  winners: string[]
}

export interface Profile {
  id: string
  displayName: string
  games: { gameId: string; played: number; won: number; bestScore: number | null }[]
  eveningsWon: number
  evenings: { code: string; date: string; ended: boolean; players: string[]; winners: string[] }[]
}
