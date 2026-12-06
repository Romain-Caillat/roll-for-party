import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { MemoryRouter, Route, Routes } from 'react-router'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { MeProvider } from '@/lib/me'
import { stubApi } from '@/test-utils'
import { LobbyPage } from './LobbyPage'
import { TopBar } from './TopBar'

const me = { id: 'a', displayName: 'Ana', currentEvening: 'WXYZ', dev: false }
const games = [{ id: 'puissance4', minPlayers: 2, maxPlayers: 2, lobbyLayer: 'puissance4', scoreOrder: null }]

function renderLobby() {
  render(
    <MemoryRouter initialEntries={['/']}>
      <MeProvider>
        <TopBar />
        <Routes>
          <Route path="/" element={<LobbyPage />} />
          <Route path="/s/:code" element={<p>session page</p>} />
        </Routes>
      </MeProvider>
    </MemoryRouter>,
  )
}

describe('LobbyPage', () => {
  afterEach(() => vi.unstubAllGlobals())

  it('shows the player, the evening banner, and lights the game element on hover', async () => {
    stubApi({ 'GET /api/me': me, 'GET /api/games': games })
    renderLobby()
    expect(await screen.findByText('Ana')).toBeInTheDocument()
    expect(screen.getByText('Soirée WXYZ')).toBeInTheDocument()

    const game = await screen.findByRole('button', { name: /Puissance 4/ })
    expect(screen.queryByTestId('tavern-highlight')).not.toBeInTheDocument()
    await userEvent.hover(game)
    expect(screen.getByTestId('tavern-highlight')).toBeInTheDocument()
    await userEvent.unhover(game)
    expect(screen.queryByTestId('tavern-highlight')).not.toBeInTheDocument()
  })

  it('creates a game and opens it', async () => {
    stubApi({ 'GET /api/me': me, 'GET /api/games': games, 'POST /api/sessions': { code: 'ABCD' } })
    renderLobby()
    await userEvent.click(await screen.findByRole('button', { name: /Puissance 4/ }))
    expect(await screen.findByText('session page')).toBeInTheDocument()
  })

  it('names a wrong code', async () => {
    stubApi({
      'GET /api/me': me,
      'GET /api/games': [],
      'POST /api/join': () => new Response(JSON.stringify({ error: { code: 'codeNotFound' } }), { status: 404 }),
    })
    renderLobby()
    expect(await screen.findByText("Aucun jeu n'est encore refait.")).toBeInTheDocument()
    await userEvent.type(screen.getByLabelText('Code de partie ou de soirée'), 'zzzz')
    await userEvent.click(screen.getByRole('button', { name: 'Rejoindre' }))
    expect(await screen.findByRole('alert')).toHaveTextContent("Aucune soirée ni partie ouverte n'a ce code.")
  })
})
