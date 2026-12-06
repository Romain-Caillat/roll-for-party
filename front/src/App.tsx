import type { ReactNode } from 'react'
import { BrowserRouter, Route, Routes } from 'react-router'
import { HealthPage } from '@/features/health/HealthPage'
import { LobbyPage } from '@/features/lobby/LobbyPage'
import { TopBar } from '@/features/lobby/TopBar'
import { EveningPage } from '@/features/evening/EveningPage'
import { ProfilePage } from '@/features/profile/ProfilePage'
import { SessionPage } from '@/features/session/SessionPage'
import { TvPage } from '@/features/tv/TvPage'
import { MeProvider } from '@/lib/me'

/** Player screens share the signed-in player and the top bar. */
function Player({ children }: { children: ReactNode }) {
  return (
    <MeProvider>
      <div className="min-h-dvh">
        <TopBar />
        {children}
      </div>
    </MeProvider>
  )
}

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/health" element={<HealthPage />} />
        <Route path="/tv" element={<TvPage />} />
        <Route path="/s/:code" element={<Player><SessionPage /></Player>} />
        <Route path="/e/:code" element={<Player><EveningPage /></Player>} />
        <Route path="/profile" element={<Player><ProfilePage /></Player>} />
        <Route path="*" element={<Player><LobbyPage /></Player>} />
      </Routes>
    </BrowserRouter>
  )
}
