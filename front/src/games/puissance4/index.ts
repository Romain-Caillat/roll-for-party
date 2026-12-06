import type { GameModule } from '../registry'
import { Board } from './Board'
import { Settings } from './Settings'
import { Tv } from './Tv'

export const puissance4: GameModule = { Board, Tv, Settings }
