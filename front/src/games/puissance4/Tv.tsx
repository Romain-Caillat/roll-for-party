import { useTranslation } from 'react-i18next'
import type { Named } from '@/lib/types'
import { Scoreboard } from './Board'
import { Grid } from './Grid'
import type { P4View } from './types'

/** The TV: the big grid and the scoreboard. */
export function Tv({ view, players }: { view: unknown; players: Named[] }) {
  const { t } = useTranslation()
  const p4 = view as P4View | null
  if (!p4) return null
  const names = p4.players.map((id) => players.find((p) => p.id === id)?.name ?? '?')
  return (
    <div className="flex flex-wrap items-start gap-8">
      <Grid view={p4} size="lg" />
      <div className="text-3xl">
        <Scoreboard view={p4} names={names} />
        {p4.roundOver && <p className="mt-4 font-bold text-brass-light">{p4.winLine ? t('games.puissance4.fourInARow') : t('games.puissance4.draw')}</p>}
      </div>
    </div>
  )
}
