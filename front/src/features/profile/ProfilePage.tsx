import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Link } from 'react-router'
import { Panel } from '@/components/tavern/Panel'
import { WoodButton } from '@/components/tavern/WoodButton'
import { api } from '@/lib/api'
import { errorText, gameName } from '@/lib/errors'
import { useMe } from '@/lib/me'
import type { Profile } from '@/lib/types'
import { useResource } from '@/lib/useResource'

/** Display name, character slot, stats and evening history
 * ([Profile screen](../../../../docs/platform/client/profile-screen.md)). */
export function ProfilePage() {
  const { t, i18n } = useTranslation()
  const me = useMe()
  const { data: profile, reload } = useResource<Profile>('/me/profile')
  const [name, setName] = useState<string | null>(null)
  const [message, setMessage] = useState<string | null>(null)

  async function rename(e: FormEvent) {
    e.preventDefault()
    setMessage(null)
    try {
      await api('PATCH', '/me', { displayName: name })
      setName(null)
      setMessage(t('profile.saved'))
      me.reload()
      reload()
    } catch (err) {
      setMessage(errorText(t, err))
    }
  }

  if (!profile) return <p className="p-6">{t('common.loading')}</p>
  const date = new Intl.DateTimeFormat(i18n.language, { dateStyle: 'medium' })

  return (
    <main className="mx-auto grid max-w-4xl gap-3 p-3 md:grid-cols-[16rem_1fr]">
      <div className="flex flex-col gap-3">
        <Panel className="flex flex-col items-center gap-2">
          <img src="/art/ui/avatar-frame.png" alt="" width={130} height={130} />
          <p className="text-sm text-wood-mid">{t('profile.characterSoon')}</p>
        </Panel>
        <Panel>
          <form onSubmit={rename} className="flex flex-col gap-2">
            <label htmlFor="display-name" className="font-bold">
              {t('profile.displayName')}
            </label>
            <input
              id="display-name"
              className="rfp-input"
              maxLength={24}
              value={name ?? profile.displayName}
              onChange={(e) => setName(e.target.value)}
            />
            <WoodButton type="submit" disabled={name === null || name.trim() === ''}>
              {t('profile.save')}
            </WoodButton>
            {message && <p role="status">{message}</p>}
          </form>
        </Panel>
        <Link to="/" className="font-bold text-brass underline">
          {t('session.backToLobby')}
        </Link>
      </div>
      <div className="flex flex-col gap-3">
        <Panel>
          <h2 className="mb-2 font-bold">{t('profile.stats')}</h2>
          <p>{t('profile.eveningsWon', { count: profile.eveningsWon })}</p>
          {profile.games.length === 0 ? (
            <p>{t('profile.noGames')}</p>
          ) : (
            <table className="mt-2 w-full text-left">
              <thead>
                <tr>
                  <th>{t('profile.game')}</th>
                  <th>{t('profile.played')}</th>
                  <th>{t('profile.won')}</th>
                  <th>{t('profile.best')}</th>
                </tr>
              </thead>
              <tbody>
                {profile.games.map((g) => (
                  <tr key={g.gameId}>
                    <td>{gameName(t, g.gameId)}</td>
                    <td>{g.played}</td>
                    <td>{g.won}</td>
                    <td>{g.bestScore ?? '–'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </Panel>
        <Panel>
          <h2 className="mb-2 font-bold">{t('profile.history')}</h2>
          {profile.evenings.length === 0 && <p>{t('profile.noEvenings')}</p>}
          <ul className="flex flex-col gap-2">
            {profile.evenings.map((e) => (
              <li key={e.code}>
                <Link to={`/e/${e.code}`} className="font-bold underline">
                  {date.format(new Date(e.date))}
                </Link>{' '}
                {e.players.join(', ')}
                <span className="block text-sm text-wood-mid">
                  {e.ended ? t('profile.winner', { names: e.winners.join(', ') }) : t('profile.running')}
                </span>
              </li>
            ))}
          </ul>
        </Panel>
      </div>
    </main>
  )
}
