/**
 * The lobby picture (art/lobby/tavern.png) and the element each game
 * lights up, as rough boxes in scene pixels `[x, y, width, height]`.
 * A game module names its box with `lobby_layer`.
 */
export const TAVERN = { src: '/art/lobby/tavern.png', width: 344, height: 192 }

export const TAVERN_LAYERS: Record<string, readonly [number, number, number, number]> = {
  quidenous: [14, 18, 44, 44],
  'bataille-navale': [18, 62, 40, 108],
  wordle: [54, 62, 40, 108],
  codenames: [183, 28, 20, 46],
  undercover: [230, 28, 20, 46],
  politix: [176, 88, 74, 40],
  blackjack: [95, 138, 90, 50],
  puissance4: [270, 108, 52, 52],
}
