import { useTranslation } from 'react-i18next'
import type { Named } from '@/lib/types'

/** Players by rank, ties on one line; `points` adds a value after each name. */
export function Ranking({ ranking, points }: { ranking: Named[][]; points?: Record<string, number> }) {
  const { t } = useTranslation()
  // A group's rank is one more than the number of players ranked above it.
  const ranks = ranking.map((_, i) => 1 + ranking.slice(0, i).reduce((n, g) => n + g.length, 0))
  return (
    <ol className="flex flex-col gap-1">
      {ranking.map((group, i) => {
        const at = ranks[i]
        return (
          <li key={group.map((p) => p.id).join()} className="flex gap-2">
            <span className="w-8 font-bold text-wood">{t('ranking.rank', { rank: at })}</span>
            <span>
              {group.map((p) => (points ? t('ranking.withPoints', { name: p.name, points: points[p.id] ?? 0 }) : p.name)).join(', ')}
            </span>
          </li>
        )
      })}
    </ol>
  )
}
