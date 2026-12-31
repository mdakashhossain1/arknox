import { logoLookFor, lookFor } from './looks';
import { isMoving, showMotion } from './motion';

/** Today's logo look, or the one asked for in the address (`?look=summer`), for checking it early. */
const look = logoLookFor(new URLSearchParams(location.search).get('look'), lookFor(new Date(), Intl.DateTimeFormat().resolvedOptions().timeZone));

if (look) {
  showMotion(isMoving());
  void import('./logoDress').then(({ dressLogo }) => document.querySelectorAll<HTMLElement>('[data-logo]').forEach((host) => dressLogo(host, look)));
}
