import { useTranslation } from 'react-i18next'
import { Link } from 'react-router'
import { useMe } from '@/lib/me'

/** Development only: identities a browser can pretend to have. */
const DEV_PLAYERS = ['Ana', 'Bob', 'Cyd', 'Dan']

function devSwitch(name: string) {
  const value = name ? encodeURIComponent(`${name.toLowerCase()}@dev.local|${name}`) : ''
  document.cookie = `rfp_dev_as=${value}; path=/; max-age=${name ? 31536000 : 0}`
  location.reload()
}

/** Avatar and name (to the profile), and the banner of the open evening. */
export function TopBar() {
  const { t } = useTranslation()
  const { data: me } = useMe()
  return (
    <header className="flex items-center gap-3 border-b-4 border-wood-dark bg-wood-mid px-3 py-2">
      <Link to="/profile" className="flex items-center gap-2 font-bold text-parchment-light">
        <img src="/art/ui/avatar-frame.png" alt="" width={32} height={32} />
        <span>{me?.displayName ?? '…'}</span>
      </Link>
      {me?.dev && (
        <select
          aria-label={t('dev.switch')}
          className="rfp-input w-20 py-0 text-xs"
          defaultValue=""
          onChange={(e) => devSwitch(e.target.value)}
        >
          <option value="">{t('dev.default')}</option>
          {DEV_PLAYERS.map((n) => (
            <option key={n} value={n}>
              {n}
            </option>
          ))}
        </select>
      )}
      <span className="flex-1" />
      {me?.currentEvening && (
        <Link to={`/e/${me.currentEvening}`} className="bg-brass px-3 py-1 font-bold whitespace-nowrap text-wood-dark">
          {t('topBar.evening', { code: me.currentEvening })}
        </Link>
      )}
    </header>
  )
}
