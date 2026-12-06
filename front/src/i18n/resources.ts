import en from './locales/en.json'
import fr from './locales/fr.json'

/**
 * English is the reference locale: every key exists in `en.json` first,
 * and `fr.json` translates it. The app is shown in French.
 */
export const defaultNS = 'translation'

export const resources = {
  en: { translation: en },
  fr: { translation: fr },
} as const
