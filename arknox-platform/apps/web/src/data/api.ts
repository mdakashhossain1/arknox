// Reads the Arknox API while the site is built. Without `ARKNOX_API_URL` nothing is read and
// the pages show the text kept in this repository. With it, an API that does not answer
// fails the build: the deployment before it stays online, instead of a new one without the
// blog, portfolio and store.

const tries = 3;
const timeLimit = 25_000;

/** The API's address, or undefined when it is not set. */
export const apiBase = (() => {
  const value = (process.env.ARKNOX_API_URL ?? '').trim().replace(/\/+$/, '');
  if (!value) return undefined;
  if (!/^https?:\/\/[^\s/]+/.test(value)) throw new Error('ARKNOX_API_URL must be an address that starts with http:// or https://.');
  return value;
})();

/**
 * What `use` makes of the API's answer at `path`; undefined with no API address or for a 404,
 * which says that one item is gone. Anything else is tried again, then fails the build.
 */
export async function fromApi<T>(path: string, use: (response: Response) => Promise<T>): Promise<T | undefined> {
  if (!apiBase) return undefined;
  let problem = '';
  for (let attempt = 1; attempt <= tries; attempt++) {
    if (attempt > 1) await new Promise((resolve) => setTimeout(resolve, 2000 * (attempt - 1)));
    try {
      const response = await fetch(`${apiBase}${path}`, { signal: AbortSignal.timeout(timeLimit) });
      if (response.status === 404) return undefined;
      if (response.ok) return await use(response);
      problem = `answered ${response.status}`;
    } catch (error) {
      problem = `failed (${error instanceof Error ? error.message : 'unknown error'})`;
    }
  }
  throw new Error(`The website was not built: ${apiBase}${path} ${problem}, tried ${tries} times. The site online now stays as it is.`);
}

/** A list at `path`, which must be there: empty only with no API address. */
export async function listFromApi(path: string, items = (body: unknown) => body): Promise<unknown[]> {
  const found = await fromApi(path, async (response) => {
    const list = items(await response.json());
    if (!Array.isArray(list)) throw new Error('not a list');
    return list as unknown[];
  });
  if (!found && apiBase) throw new Error(`The website was not built: ${apiBase}${path} was not found. Check ARKNOX_API_URL.`);
  return found ?? [];
}
