import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useNavigate } from 'react-router'
import { Panel } from '@/components/tavern/Panel'
import { WoodButton } from '@/components/tavern/WoodButton'
import { gameModules } from '@/games/registry'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import type { Evening, GameInfo } from '@/lib/types'
import { useResource } from '@/lib/useResource'

/** The host picks a game, its settings, and the players when it has a maximum. */
export function LaunchGame({ evening, onError }: { evening: Evening; onError: (message: string | null) => void }) {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const { data: games } = useResource<GameInfo[]>('/games')
  const [gameId, setGameId] = useState('')
  const [settings, setSettings] = useState<unknown>(null)
  const [picked, setPicked] = useState<string[]>([])

  const present = evening.members.filter((m) => m.present)
  const game = games?.find((g) => g.id === gameId)
  const mustPick = !!game && present.length > game.maxPlayers
  const Settings = game ? gameModules[game.id]?.Settings : undefined
  const busy = evening.current?.status === 'playing'

  async function launch() {
    onError(null)
    try {
      const r = await api<{ code: string }>('POST', `/evenings/${evening.code}/games`, {
        gameId,
        settings,
        players: mustPick ? picked : undefined,
      })
      navigate(`/s/${r.code}`)
    } catch (e) {
      onError(errorText(t, e))
    }
  }

  return (
    <Panel className="flex flex-col gap-2">
      <h2 className="font-bold">{t('evening.launch')}</h2>
      <select
        className="rfp-input"
        aria-label={t('evening.pickGame')}
        value={gameId}
        onChange={(e) => {
          setGameId(e.target.value)
          setSettings(null)
          setPicked([])
        }}
      >
        <option value="">{t('evening.pickGame')}</option>
        {games?.map((g) => (
          <option key={g.id} value={g.id}>
            {gameName(t, g.id)}
          </option>
        ))}
      </select>
      {Settings && <Settings value={settings} onChange={setSettings} />}
      {mustPick && game && (
        <fieldset className="flex flex-col gap-1">
          <legend>{t('evening.pickPlayers', { max: game.maxPlayers })}</legend>
          {present.map((m) => (
            <label key={m.id} className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={picked.includes(m.id)}
                disabled={!picked.includes(m.id) && picked.length >= game.maxPlayers}
                onChange={(e) =>
                  setPicked((p) => (e.target.checked ? [...p, m.id] : p.filter((id) => id !== m.id)))
                }
              />
              {m.name}
            </label>
          ))}
        </fieldset>
      )}
      <WoodButton
        disabled={!game || busy || (mustPick && picked.length < game.minPlayers)}
        onClick={() => void launch()}
      >
        {busy ? t('evening.gameRunning') : t('evening.launchButton')}
      </WoodButton>
    </Panel>
  )
}
