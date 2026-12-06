import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Link, useNavigate, useParams } from 'react-router'
import { Panel } from '@/components/tavern/Panel'
import { Ranking } from '@/components/tavern/Ranking'
import { WoodButton } from '@/components/tavern/WoodButton'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import { useMe } from '@/lib/me'
import type { Evening } from '@/lib/types'
import { useResource } from '@/lib/useResource'
import { LaunchGame } from './LaunchGame'

/** The evening room: ranking, games played, and the host's controls
 * ([Evenings and scores](../../../../docs/platform/server/evenings-and-scores.md)). */
export function EveningPage() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const code = useParams().code ?? ''
  const { data: me } = useMe()
  const { data: evening, error: loadError } = useResource<Evening>(`/evenings/${code}`, [`evening:${code}`])
  const [error, setError] = useState<string | null>(null)
  const pulled = useRef<string | null>(null)

  const member = evening?.members.find((m) => m.id === me?.id)
  const present = !!member?.present
  const host = !!me && evening?.hostId === me.id

  // Everyone present is pulled into each game the host launches, once.
  const current = evening?.current
  useEffect(() => {
    if (present && current?.status === 'playing' && pulled.current !== current.code) {
      pulled.current = current.code
      navigate(`/s/${current.code}`)
    }
  }, [present, current, navigate])

  async function call(path: string) {
    setError(null)
    try {
      await api('POST', `/evenings/${code}${path}`)
      return true
    } catch (e) {
      setError(errorText(t, e))
      return false
    }
  }

  if (loadError) {
    return (
      <Panel className="mx-auto mt-6 max-w-md">
        <p role="alert">{errorText(t, loadError)}</p>
        <Link to="/" className="font-bold underline">
          {t('session.backToLobby')}
        </Link>
      </Panel>
    )
  }
  if (!evening || !me) return <p className="p-6">{t('common.loading')}</p>

  const winners = evening.members.filter((m) => evening.winners.includes(m.id))

  return (
    <main className="mx-auto grid max-w-5xl gap-3 p-3 md:grid-cols-[1fr_20rem]">
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap items-baseline gap-3">
          <h1 className="text-2xl font-bold text-brass-light">{t('evening.title', { code: evening.code })}</h1>
          <span className="flex-1" />
          <Link to="/" className="font-bold text-brass underline">
            {t('session.backToLobby')}
          </Link>
        </div>
        {evening.endedAt && (
          <Panel>
            <h2 className="text-xl font-bold">{t('evening.ended')}</h2>
            <p className="text-lg">{t('evening.winners', { names: winners.map((w) => w.name).join(', ') })}</p>
          </Panel>
        )}
        {current && current.status !== 'ended' && (
          <Panel className="flex items-center gap-3">
            <span className="flex-1">{t('evening.currentGame', { game: gameName(t, current.gameId) })}</span>
            <WoodButton onClick={() => navigate(`/s/${current.code}`)}>{t('evening.goToGame')}</WoodButton>
          </Panel>
        )}
        <Panel>
          <h2 className="mb-2 font-bold">{t('evening.ranking')}</h2>
          <ol className="flex flex-col gap-1">
            {evening.members.map((m) => (
              <li key={m.id} className={m.present ? '' : 'text-stone line-through'}>
                <span className="font-bold">{m.name}</span> {t('evening.points', { count: m.points })}
                {m.id === evening.hostId && <span className="ml-2 text-sm text-wood">{t('session.host')}</span>}
              </li>
            ))}
          </ol>
        </Panel>
        <Panel>
          <h2 className="mb-2 font-bold">{t('evening.gamesPlayed')}</h2>
          {evening.games.length === 0 && <p>{t('evening.noGamesYet')}</p>}
          <ul className="flex flex-col gap-3">
            {evening.games.map((g) => (
              <li key={g.code}>
                <p className="font-bold">{gameName(t, g.gameId)}</p>
                <Ranking ranking={g.ranking} />
              </li>
            ))}
          </ul>
        </Panel>
      </div>
      <div className="flex flex-col gap-3">
        {!evening.endedAt && !present && (
          <WoodButton onClick={() => void call('/join')}>{t('evening.join')}</WoodButton>
        )}
        {!evening.endedAt && host && <LaunchGame evening={evening} onError={setError} />}
        {!evening.endedAt && (
          <Panel>
            <p>{t('evening.tvHint', { code: evening.code })}</p>
          </Panel>
        )}
        {!evening.endedAt && present && (
          <div className="flex flex-col gap-2">
            {host && (
              <WoodButton
                onClick={() => {
                  if (confirm(t('evening.endConfirm'))) void call('/end')
                }}
              >
                {t('evening.end')}
              </WoodButton>
            )}
            <WoodButton
              onClick={() =>
                void call('/leave').then((ok) => {
                  if (ok) navigate('/')
                })
              }
            >
              {t('evening.leave')}
            </WoodButton>
          </div>
        )}
        {error && (
          <p role="alert" className="font-semibold text-bad">
            {error}
          </p>
        )}
      </div>
    </main>
  )
}
