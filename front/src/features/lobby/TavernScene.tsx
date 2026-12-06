import { useEffect, useRef, useState } from 'react'
import { TAVERN, TAVERN_LAYERS } from './tavern'

/**
 * The tavern at the largest integer scale that fits its box. When a game is
 * highlighted, the picture darkens and the game's element stays lit with a
 * white outline ([Lobby screen](../../../../docs/platform/client/lobby-screen.md)).
 */
export function TavernScene({ highlight }: { highlight: string | null }) {
  const box = useRef<HTMLDivElement>(null)
  const [scale, setScale] = useState(1)

  useEffect(() => {
    const el = box.current
    if (!el || typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(([entry]) => {
      setScale(Math.max(1, Math.floor(entry.contentRect.width / TAVERN.width)))
    })
    observer.observe(el)
    return () => observer.disconnect()
  }, [])

  const layer = highlight ? TAVERN_LAYERS[highlight] : undefined
  const width = TAVERN.width * scale
  const height = TAVERN.height * scale

  return (
    <div ref={box} className="flex w-full justify-center overflow-hidden">
      <div className="relative shrink-0" style={{ width, height }} data-testid="tavern">
        <img src={TAVERN.src} alt="" width={width} height={height} className="block" />
        <div
          className="pointer-events-none absolute inset-0 bg-ink transition-opacity duration-150"
          style={{ opacity: layer ? 0.6 : 0 }}
        />
        {layer && (
          <div
            data-testid="tavern-highlight"
            className="pointer-events-none absolute"
            style={{
              left: layer[0] * scale,
              top: layer[1] * scale,
              width: layer[2] * scale,
              height: layer[3] * scale,
              backgroundImage: `url(${TAVERN.src})`,
              backgroundSize: `${width}px ${height}px`,
              backgroundPosition: `-${layer[0] * scale}px -${layer[1] * scale}px`,
              imageRendering: 'pixelated',
              boxShadow: `0 0 0 ${scale}px #fff`,
            }}
          />
        )}
      </div>
    </div>
  )
}
