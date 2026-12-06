import { useTranslation } from 'react-i18next'
import type { SettingsProps } from '../registry'

const SERIES = [1, 3, 5]

/** The host picks a single round or a best of 3 or 5. */
export function Settings({ value, onChange }: SettingsProps) {
  const { t } = useTranslation()
  const rounds = (value as { rounds?: number } | null)?.rounds ?? 1
  return (
    <fieldset className="flex flex-wrap items-center gap-3">
      <legend className="font-bold">{t('games.puissance4.series')}</legend>
      {SERIES.map((n) => (
        <label key={n} className="flex items-center gap-1">
          <input type="radio" name="p4-rounds" checked={rounds === n} onChange={() => onChange({ rounds: n })} />
          {t('games.puissance4.seriesOf', { count: n })}
        </label>
      ))}
    </fieldset>
  )
}
