import { createContext, useContext, type ReactNode } from 'react'
import type { Me } from './types'
import { useResource, type Resource } from './useResource'

const MeContext = createContext<Resource<Me> | null>(null)

/** The signed-in player, loaded once and reloaded by screens that change it. */
export function MeProvider({ children }: { children: ReactNode }) {
  const me = useResource<Me>('/me')
  return <MeContext value={me}>{children}</MeContext>
}

export function useMe(): Resource<Me> {
  const me = useContext(MeContext)
  if (!me) throw new Error('useMe outside MeProvider')
  return me
}
