import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { Session } from '@/lib/types'
import { Board } from './Board'
import type { P4View } from './types'

function board(cells: [number, number, 0 | 1][]): P4View['board'] {
  const b: P4View['board'] = Array.from({ length: 6 }, () => Array<0 | 1 | null>(7).fill(null))
  for (const [r, c, seat] of cells) b[r][c] = seat
  return b
}

function session(game: Partial<P4View>): Session {
  const view: P4View = {
    board: board([]),
    players: ['a', 'b'],
    turn: 0,
    rounds: 1,
    round: 1,
    wins: [0, 0],
    lastMove: null,
    winLine: null,
    roundOver: false,
    finished: false,
    you: 0,
    ...game,
  }
  return {
    code: 'ABCD',
    gameId: 'puissance4',
    status: 'playing',
    hostId: 'a',
    eveningCode: null,
    nextCode: null,
    settings: null,
    players: [
      { id: 'a', name: 'Ana' },
      { id: 'b', name: 'Bob' },
    ],
    you: { id: 'a', seated: true, host: true },
    game: view,
    result: null,
  }
}

describe('Puissance 4 board', () => {
  it('drops a token in the clicked column on my turn', async () => {
    const act = vi.fn().mockResolvedValue(undefined)
    render(<Board session={session({})} act={act} />)
    expect(screen.getByRole('status')).toHaveTextContent('À toi : choisis une colonne.')
    await userEvent.click(screen.getAllByRole('button', { name: 'Colonne 4' })[0])
    expect(act).toHaveBeenCalledWith({ type: 'drop', column: 3 })
  })

  it('locks the grid while the other player thinks', () => {
    render(<Board session={session({ turn: 1 })} act={vi.fn()} />)
    expect(screen.getByRole('status')).toHaveTextContent('Bob joue.')
    expect(screen.getAllByRole('button', { name: 'Colonne 1' })[0]).toBeDisabled()
  })

  it('outlines the four winning tokens and offers the next round', () => {
    const line: [number, number][] = [
      [5, 0],
      [5, 1],
      [5, 2],
      [5, 3],
    ]
    render(
      <Board
        session={session({
          board: board([...line.map(([r, c]) => [r, c, 1] as [number, number, 1]), [4, 0, 0]]),
          winLine: line,
          roundOver: true,
          rounds: 3,
          wins: [0, 1],
        })}
        act={vi.fn()}
      />,
    )
    expect(screen.getByRole('status')).toHaveTextContent('Bob aligne quatre jetons !')
    expect(screen.getAllByTestId('p4-winning')).toHaveLength(4)
    expect(screen.getByRole('button', { name: 'Manche suivante' })).toBeInTheDocument()
  })
})
