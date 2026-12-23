const key = 'reloaded-for-new-code'

/**
 * After a release, an open page can ask for a code file that is gone. Loading the page again
 * gets the new files; a second failure within a minute is left to the error page.
 */
export function reloadOnNewCode(reload = () => window.location.reload()) {
  const failed = () => {
    if (Date.now() - Number(sessionStorage.getItem(key)) < 60_000) return
    sessionStorage.setItem(key, String(Date.now()))
    reload()
  }
  window.addEventListener('vite:preloadError', failed)
  return () => window.removeEventListener('vite:preloadError', failed)
}
