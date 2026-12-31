import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, expect, test } from 'vitest'
import { ThemeToggle } from '../shell/ThemeToggle'

beforeEach(() => {
  localStorage.clear()
  document.documentElement.classList.remove('dark')
})

test('the toggle switches between light and dark and remembers the choice', async () => {
  localStorage.setItem('arknox.theme', 'light')
  render(<ThemeToggle />)

  await userEvent.click(screen.getByRole('button'))
  expect(localStorage.getItem('arknox.theme')).toBe('dark')
  expect(document.documentElement.classList.contains('dark')).toBe(true)

  await userEvent.click(screen.getByRole('button'))
  expect(localStorage.getItem('arknox.theme')).toBe('light')
  expect(document.documentElement.classList.contains('dark')).toBe(false)
})
