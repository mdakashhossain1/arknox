import { act, renderHook } from '@testing-library/react'
import { expect, test } from 'vitest'
import { useDraft } from '../useDraft'

type Form = { name: string; price: number; title: { en: string; hi?: string } }
const form: Form = { name: 'Kit', price: 100, title: { en: 'Kit' } }

test('a rebase moves untouched fields to the new values and keeps changed ones', () => {
  const { result } = renderHook(() => useDraft(form))
  act(() => result.current.set({ name: 'My kit' }))
  act(() => void result.current.rebase({ name: 'Their kit', price: 200, title: { en: 'Kit', hi: 'किट' } }))
  expect(result.current.draft).toEqual({ name: 'My kit', price: 200, title: { en: 'Kit', hi: 'किट' } })
  expect(result.current.dirty).toBe(true)
})

test('a draft nobody touched is not a change after a rebase, whatever the order of its keys', () => {
  const { result } = renderHook(() => useDraft(form))
  act(() => void result.current.rebase({ title: { hi: 'किट', en: 'Kit 2' }, price: 200, name: 'Kit 2' }))
  expect(result.current.draft.title).toEqual({ en: 'Kit 2', hi: 'किट' })
  expect(result.current.dirty).toBe(false)
})

test('an emptied translation is no change, so a new one from the server is taken', () => {
  const { result } = renderHook(() => useDraft(form))
  act(() => result.current.set({ title: { en: 'Kit', hi: '' } }))
  expect(result.current.dirty).toBe(false)
  act(() => void result.current.rebase({ ...form, title: { en: 'Kit', hi: 'किट' } }))
  expect(result.current.draft.title.hi).toBe('किट')
})

test('a save takes the cleaned values, unless something was typed while it ran', () => {
  const { result } = renderHook(() => useDraft(form))
  act(() => result.current.set({ name: 'Two ' }))
  const sent = result.current.draft
  act(() => result.current.commit({ ...sent, name: 'Two' }, sent))
  expect(result.current.draft.name).toBe('Two')
  expect(result.current.dirty).toBe(false)

  const again = result.current.draft
  act(() => result.current.set({ name: 'Three' }))
  act(() => result.current.commit(again, again))
  expect(result.current.draft.name).toBe('Three')
  expect(result.current.dirty).toBe(true)
})
