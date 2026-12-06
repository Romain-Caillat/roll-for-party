import { useState, type CSSProperties } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import { COLS, landingRow, TOKEN, type P4View } from './types'

/**
 * The wooden board. `onDrop` makes the columns playable and shows where
 * the token would land; without it the grid is read-only (spectators, TV).
 */
export function Grid({ view, onDrop, size = 'md' }: { view: P4View; onDrop?: (column: number) => void; size?: 'md' | 'lg' }) {
  const { t } = useTranslation()
  const [hover, setHover] = useState<number | null>(null)
  const preview = onDrop && hover !== null ? landingRow(view.board, hover) : -1
  const won = new Set(view.winLine?.map(([r, c]) => `${r}:${c}`))
  const cell = size === 'lg' ? 'size-20' : 'size-10 sm:size-14'

  return (
    <div
      className="inline-grid gap-1 border-4 border-wood-dark bg-wood p-2 shadow-[inset_0_-4px_0_var(--color-wood-mid)] sm:gap-2"
      style={{ gridTemplateColumns: `repeat(${COLS}, auto)` }}
      onMouseLeave={() => setHover(null)}
      data-testid="p4-grid"
    >
      {view.board.map((row, r) =>
        row.map((seat, c) => {
          const last = view.lastMove?.[0] === r && view.lastMove?.[1] === c
          return (
            <button
              key={`${r}:${c}`}
              type="button"
              disabled={!onDrop}
              aria-label={t('games.puissance4.column', { column: c + 1 })}
              className={cn(cell, 'relative rounded-full bg-ink shadow-[inset_0_3px_0_#000]', onDrop && 'cursor-pointer')}
              onMouseEnter={() => setHover(c)}
              onFocus={() => setHover(c)}
              onClick={() => onDrop?.(c)}
            >
              {seat !== null && (
                <span
                  data-testid={won.has(`${r}:${c}`) ? 'p4-winning' : undefined}
                  className={cn(
                    'absolute inset-1 rounded-full shadow-[inset_0_-3px_0_rgba(0,0,0,0.35)]',
                    TOKEN[seat],
                    last && 'animate-[p4-drop_0.35s_ease-in]',
                    won.has(`${r}:${c}`) && 'ring-4 ring-white',
                  )}
                  style={last ? ({ '--p4-from': `-${(r + 1) * 110}%` } as CSSProperties) : undefined}
                />
              )}
              {seat === null && r === preview && view.you !== null && (
                <span className={cn('absolute inset-1 rounded-full opacity-40', TOKEN[view.you])} />
              )}
            </button>
          )
        }),
      )}
    </div>
  )
}
