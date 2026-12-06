import { useEffect, useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { useNavigate } from 'react-router'
import { Panel } from '@/components/tavern/Panel'
import { WoodButton } from '@/components/tavern/WoodButton'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import { useMe } from '@/lib/me'
import type { Evening, GameInfo, Session } from '@/lib/types'
import { useResource } from '@/lib/useResource'
import { TavernScene } from './TavernScene'

/** The home screen: the tavern and the menu ([Lobby screen](../../../../docs/platform/client/lobby-screen.md)). */
export function LobbyPage() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const me = useMe()
  const { data: games } = useResource<GameInfo[]>('/games')
  const [highlight, setHighlight] = useState<string | null>(null)
  const [code, setCode] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const { reload } = me
  useEffect(reload, [reload])

  async function run(task: () => Promise<string>) {
    setBusy(true)
    setError(null)
    try {
      navigate(await task())
    } catch (e) {
      setError(errorText(t, e))
      setBusy(false)
    }
  }

  function join(e: FormEvent) {
    e.preventDefault()
    void run(async () => {
      const r = await api<{ kind: 'evening' | 'session'; code: string }>('POST', '/join', { code })
      return r.kind === 'evening' ? `/e/${r.code}` : `/s/${r.code}`
    })
  }

  return (
    <main className="mx-auto flex max-w-6xl flex-col gap-4 p-3 md:flex-row md:items-start">
      <div className="md:flex-1">
        <TavernScene highlight={highlight} />
      </div>
      <Panel className="flex flex-col gap-3 md:w-80">
        <form onSubmit={join} className="flex gap-2">
          <input
            className="rfp-input w-24 font-mono text-lg tracking-widest uppercase"
            value={code}
            maxLength={4}
            placeholder={t('lobby.codePlaceholder')}
            aria-label={t('lobby.codeLabel')}
            onChange={(e) => setCode(e.target.value.toUpperCase())}
          />
          <WoodButton type="submit" className="flex-1" disabled={busy || code.length !== 4}>
            {t('lobby.join')}
          </WoodButton>
        </form>
        <WoodButton
          disabled={busy}
          onClick={() => void run(async () => `/e/${(await api<Evening>('POST', '/evenings')).code}`)}
        >
          {t('lobby.startEvening')}
        </WoodButton>
        {error && (
          <p role="alert" className="font-semibold text-bad">
            {error}
          </p>
        )}
        <h2 className="mt-2 text-sm font-bold tracking-wider text-wood-mid uppercase">{t('lobby.games')}</h2>
        {games?.length === 0 && <p>{t('lobby.noGames')}</p>}
        <ul className="flex flex-col gap-2">
          {games?.map((g) => (
            <li key={g.id}>
              <button
                type="button"
                disabled={busy}
                className="w-full border-3 border-wood bg-parchment-light px-3 py-2 text-left font-bold hover:border-wood-dark hover:bg-brass-light focus-visible:border-wood-dark focus-visible:bg-brass-light focus-visible:outline-none"
                onMouseEnter={() => setHighlight(g.lobbyLayer)}
                onMouseLeave={() => setHighlight(null)}
                onFocus={() => setHighlight(g.lobbyLayer)}
                onBlur={() => setHighlight(null)}
                onClick={() =>
                  void run(async () => `/s/${(await api<Session>('POST', '/sessions', { gameId: g.id })).code}`)
                }
              >
                {gameName(t, g.id)}
                <small className="block font-normal text-wood-mid">
                  {t('lobby.players', { min: g.minPlayers, max: g.maxPlayers })}
                </small>
              </button>
            </li>
          ))}
        </ul>
      </Panel>
    </main>
  )
}
