import { useEffect, useState } from 'react'

/** `from` is for a dialog opened out of another one, whose own button goes away with it. */
export function useReturnFocus(from?: Element) {
  const [opener] = useState(() => from ?? document.activeElement)
  useEffect(
    () => () => {
      setTimeout(() => {
        if (document.activeElement === document.body && opener instanceof HTMLElement && opener.isConnected) opener.focus()
      })
    },
    [opener],
  )
}
