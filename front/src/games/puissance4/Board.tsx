import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Panel } from '@/components/tavern/Panel'
import { WoodButton } from '@/components/tavern/WoodButton'
import { errorText } from '@/lib/errors'
import { cn } from '@/lib/utils'
import type { BoardProps } from '../registry'
import { Grid } from './Grid'
import { TOKEN, type P4View } from './types'

/** Scores and whose turn it is, shared by the player screen and the TV. */
export function Scoreboard({ view, names }: { view: P4View; names: string[] }) {
  const { t } = useTranslation()
  return (
    <div className="flex flex-col gap-1">
      {view.rounds > 1 && <p>{t('games.puissance4.round', { round: view.round, rounds: view.rounds })}</p>}
      {view.players.map((_, seat) => (
        <p key={seat} className={cn('flex items-center gap-2', !view.roundOver && view.turn === seat && 'font-bold')}>
          <span className={cn('inline-block size-4 rounded-full', TOKEN[seat])} />
          {names[seat]}
          {view.rounds > 1 && <span>{t('games.puissance4.wins', { count: view.wins[seat] })}</span>}
          {!view.roundOver && view.turn === seat && <span>{t('games.puissance4.toPlay')}</span>}
        </p>
      ))}
    </div>
  )
}

/** One player's screen, or a spectator's. */
export function Board({ session, act }: BoardProps) {
  const { t } = useTranslation()
  const view = session.game as P4View | null
  const [error, setError] = useState<string | null>(null)
  if (!view) return null

  const names = view.players.map((id) => session.players.find((p) => p.id === id)?.name ?? '?')
  const myTurn = view.you !== null && view.turn === view.you && !view.roundOver && !view.finished
  const send = (action: unknown) => {
    setError(null)
    act(action).catch((e: unknown) => setError(errorText(t, e, 'puissance4')))
  }
  const roundWinner = view.winLine ? view.board[view.winLine[0][0]][view.winLine[0][1]] : null

  let status: string
  if (view.roundOver) {
    status = roundWinner === null ? t('games.puissance4.draw') : t('games.puissance4.roundWon', { name: names[roundWinner] })
  } else if (myTurn) {
    status = t('games.puissance4.yourTurn')
  } else {
    status = t('games.puissance4.theirTurn', { name: names[view.turn] })
  }

  return (
    <div className="flex flex-col items-center gap-3 md:flex-row md:items-start">
      <Grid view={view} onDrop={myTurn ? (column) => send({ type: 'drop', column }) : undefined} />
      <Panel className="flex w-full flex-col gap-2 md:w-72">
        <p role="status" className="text-lg font-bold">
          {status}
        </p>
        <Scoreboard view={view} names={names} />
        {view.roundOver && !view.finished && view.you !== null && (
          <WoodButton onClick={() => send({ type: 'nextRound' })}>{t('games.puissance4.nextRound')}</WoodButton>
        )}
        {error && (
          <p role="alert" className="font-semibold text-bad">
            {error}
          </p>
        )}
      </Panel>
    </div>
  )
}
