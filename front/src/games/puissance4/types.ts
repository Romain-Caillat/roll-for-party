/** The view `games/puissance4` sends (`State::view`). */
export interface P4View {
  /** Rows top to bottom; a cell holds the seat (0 or 1) of its token. */
  board: (0 | 1 | null)[][]
  players: [string, string]
  turn: 0 | 1
  rounds: number
  round: number
  wins: [number, number]
  lastMove: [number, number] | null
  winLine: [number, number][] | null
  roundOver: boolean
  finished: boolean
  /** This viewer's seat, `null` for a spectator or the TV. */
  you: 0 | 1 | null
}

const ROWS = 6
export const COLS = 7

/** Seat 0 plays brass, seat 1 red. */
export const TOKEN = ['bg-brass', 'bg-bad'] as const

/** The row a token dropped in `column` lands on, or -1 when it is full. */
export function landingRow(board: P4View['board'], column: number): number {
  for (let row = ROWS - 1; row >= 0; row--) if (board[row][column] === null) return row
  return -1
}
