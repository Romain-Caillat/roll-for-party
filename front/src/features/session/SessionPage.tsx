import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Link, useNavigate, useParams } from 'react-router'
import { Panel } from '@/components/tavern/Panel'
import { Ranking } from '@/components/tavern/Ranking'
import { WoodButton } from '@/components/tavern/WoodButton'
import { gameModules } from '@/games/registry'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import type { GameInfo, Session } from '@/lib/types'
import { useResource } from '@/lib/useResource'

/** One game: its waiting room, then the game's own board, then the result. */
export function SessionPage() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const code = useParams().code ?? ''
  const { data: session, error: loadError } = useResource<Session>(`/sessions/${code}`, [`session:${code}`])
  const { data: games } = useResource<GameInfo[]>('/games')
  const [error, setError] = useState<string | null>(null)

  async function call(path: string, body?: unknown) {
    setError(null)
    try {
      return await api<Session & { code: string }>('POST', `/sessions/${code}${path}`, body)
    } catch (e) {
      setError(errorText(t, e))
      return null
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
  if (!session) return <p className="p-6">{t('common.loading')}</p>

  const info = games?.find((g) => g.id === session.gameId)
  const module = gameModules[session.gameId]
  const back = session.eveningCode ? `/e/${session.eveningCode}` : '/'
  const act = async (action: unknown) => {
    await api('POST', `/sessions/${code}/actions`, action)
  }

  return (
    <main className="mx-auto flex max-w-4xl flex-col gap-3 p-3">
      <div className="flex flex-wrap items-baseline gap-3">
        <h1 className="text-2xl font-bold text-brass-light">{gameName(t, session.gameId)}</h1>
        <span className="font-mono text-lg tracking-widest">{t('session.code', { code: session.code })}</span>
        <span className="flex-1" />
        <Link to={back} className="font-bold text-brass underline">
          {session.eveningCode ? t('session.backToEvening') : t('session.backToLobby')}
        </Link>
      </div>

      {session.status === 'lobby' && (
        <Panel className="flex flex-col gap-3">
          <h2 className="font-bold">{t('session.players', { count: session.players.length, max: info?.maxPlayers ?? '?' })}</h2>
          <ul className="flex flex-col gap-1">
            {session.players.map((p) => (
              <li key={p.id}>
                {p.name}
                {p.id === session.hostId && <span className="ml-2 text-sm text-wood">{t('session.host')}</span>}
              </li>
            ))}
          </ul>
          {module?.Settings && session.you.host && (
            <module.Settings
              value={session.settings}
              onChange={(settings) => {
                api('PUT', `/sessions/${code}/settings`, { settings }).catch((e: unknown) => setError(errorText(t, e)))
              }}
            />
          )}
          <div className="flex flex-wrap gap-2">
            {!session.you.seated && <WoodButton onClick={() => void call('/join')}>{t('session.join')}</WoodButton>}
            {session.you.host ? (
              <WoodButton
                disabled={!!info && session.players.length < info.minPlayers}
                onClick={() => void call('/start')}
              >
                {t('session.start')}
              </WoodButton>
            ) : (
              session.you.seated && <p>{t('session.waitingForHost')}</p>
            )}
            {session.you.seated && (
              <WoodButton
                onClick={() =>
                  void call('/leave').then((r) => {
                    if (r) navigate(back)
                  })
                }
              >
                {t('session.leave')}
              </WoodButton>
            )}
          </div>
        </Panel>
      )}

      {session.status !== 'lobby' &&
        (module ? <module.Board session={session} act={act} /> : <Panel>{t('session.noScreen')}</Panel>)}

      {session.status === 'ended' && session.result && (
        <Panel className="flex flex-col gap-2">
          <h2 className="font-bold">{t('session.result')}</h2>
          <Ranking ranking={session.result.ranking} />
          {!session.eveningCode && session.you.seated && (
            <WoodButton
              onClick={() =>
                void call('/rematch').then((r) => {
                  if (r) navigate(`/s/${r.code}`)
                })
              }
            >
              {session.nextCode ? t('session.joinRematch') : t('session.rematch')}
            </WoodButton>
          )}
        </Panel>
      )}

      {error && (
        <p role="alert" className="font-semibold text-bad">
          {error}
        </p>
      )}
    </main>
  )
}
