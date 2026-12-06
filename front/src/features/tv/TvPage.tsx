import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Panel } from '@/components/tavern/Panel'
import { Ranking } from '@/components/tavern/Ranking'
import { WoodButton } from '@/components/tavern/WoodButton'
import { gameModules } from '@/games/registry'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import { useLive } from '@/lib/live'
import type { Evening, GameResult, Named, Session } from '@/lib/types'
import { useResource } from '@/lib/useResource'

interface TvState {
  evening: Evening
  current: {
    code: string
    gameId: string
    status: Session['status']
    players: Named[]
    tv: unknown
    result: GameResult | null
  } | null
}

/** The TV: paired once with an evening code, then read-only, readable from
 * a sofa ([TV view](../../../../docs/platform/client/tv-view.md)). */
export function TvPage() {
  const { t } = useTranslation()
  const { data, error, reload } = useResource<TvState>('/tv')
  const topics = data ? [`evening:${data.evening.code}`, data.current ? `session:${data.current.code}` : ''] : []

  return (
    <div className="min-h-dvh bg-ink p-6 text-2xl text-parchment">
      {error?.status === 401 || error?.status === 404 ? (
        <PairForm onPaired={reload} />
      ) : data ? (
        <TvLive state={data} topics={topics} onChange={reload} />
      ) : (
        <p>{error ? errorText(t, error) : t('common.loading')}</p>
      )}
    </div>
  )
}

function PairForm({ onPaired }: { onPaired: () => void }) {
  const { t } = useTranslation()
  const [code, setCode] = useState('')
  const [error, setError] = useState<string | null>(null)

  async function pair(e: FormEvent) {
    e.preventDefault()
    try {
      await api('POST', '/tv/pair', { code })
      onPaired()
    } catch (err) {
      setError(errorText(t, err))
    }
  }

  return (
    <Panel className="mx-auto mt-20 flex max-w-2xl flex-col gap-6 text-3xl">
      <h1 className="text-5xl font-bold">{t('tv.pairTitle')}</h1>
      <form onSubmit={pair} className="flex gap-3">
        <input
          className="rfp-input w-48 font-mono text-5xl tracking-widest uppercase"
          maxLength={4}
          value={code}
          aria-label={t('lobby.codeLabel')}
          onChange={(e) => setCode(e.target.value.toUpperCase())}
        />
        <WoodButton type="submit" className="flex-1 text-3xl" disabled={code.length !== 4}>
          {t('tv.pair')}
        </WoodButton>
      </form>
      {error && <p role="alert">{error}</p>}
    </Panel>
  )
}

function TvLive({ state, topics, onChange }: { state: TvState; topics: string[]; onChange: () => void }) {
  const { t } = useTranslation()
  useLive(topics, onChange)
  const { evening, current } = state
  const playing = current && current.status !== 'ended'
  const Tv = current ? gameModules[current.gameId]?.Tv : undefined
  const winners = evening.members.filter((m) => evening.winners.includes(m.id))

  if (evening.endedAt) {
    return (
      <div className="mt-16 text-center">
        <p className="text-3xl text-brass">{t('evening.ended')}</p>
        <p className="mt-6 text-6xl font-bold text-brass-light">{winners.map((w) => w.name).join(', ')}</p>
      </div>
    )
  }
  const ranking = (
    <Panel>
      <h2 className="mb-4 font-bold">{t('evening.ranking')}</h2>
      <ol className="flex flex-col gap-3">
        {evening.members
          .filter((m) => m.present)
          .map((m) => (
            <li key={m.id} className="flex justify-between gap-6">
              <span className="font-bold">{m.name}</span>
              <span>{m.points}</span>
            </li>
          ))}
      </ol>
    </Panel>
  )

  // During a game: the game's own TV view, the ranking beside it.
  if (playing && current) {
    return (
      <div className="grid gap-6 lg:grid-cols-[1fr_28rem]">
        <section>
          <h1 className="mb-4 text-5xl font-bold text-brass-light">{gameName(t, current.gameId)}</h1>
          {Tv ? <Tv view={current.tv} players={current.players} /> : <p>{current.players.map((p) => p.name).join(', ')}</p>}
        </section>
        <div className="text-3xl">{ranking}</div>
      </div>
    )
  }
  // Between games: the ranking fills the screen.
  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-6 text-4xl">
      <h1 className="text-center text-6xl font-bold text-brass-light">{t('evening.title', { code: evening.code })}</h1>
      {current?.result && (
        <Panel className="text-3xl">
          <h2 className="mb-2 font-bold">{gameName(t, current.gameId)}</h2>
          <Ranking ranking={current.result.ranking} />
        </Panel>
      )}
      {ranking}
      <p className="text-center text-3xl text-brass">{t('tv.joinHint', { code: evening.code })}</p>
    </div>
  )
}
