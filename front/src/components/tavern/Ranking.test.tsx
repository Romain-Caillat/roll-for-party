import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'
import { Ranking } from './Ranking'

describe('Ranking', () => {
  it('puts tied players on one line and skips the ranks they take', () => {
    render(
      <Ranking
        ranking={[
          [
            { id: 'a', name: 'Ana' },
            { id: 'b', name: 'Bob' },
          ],
          [{ id: 'c', name: 'Cyd' }],
        ]}
      />,
    )
    const rows = screen.getAllByRole('listitem')
    expect(rows[0]).toHaveTextContent('1.Ana, Bob')
    expect(rows[1]).toHaveTextContent('3.Cyd')
  })
})
