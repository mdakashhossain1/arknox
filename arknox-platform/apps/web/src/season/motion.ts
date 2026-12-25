// The pause choice, kept in one place and shown to the CSS as <html data-motion="on|off">.
const KEY = 'arknox-season-motion';

function saved() {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}

/** Their own choice, else no when the system asks for less motion. */
export const isMoving = () => {
  const choice = saved();
  return choice ? choice === 'on' : !matchMedia('(prefers-reduced-motion: reduce)').matches;
};

export const showMotion = (moving: boolean) => {
  document.documentElement.dataset.motion = moving ? 'on' : 'off';
};

export function setMoving(moving: boolean) {
  try {
    localStorage.setItem(KEY, moving ? 'on' : 'off');
  } catch {
    // Storage is blocked: the choice lasts for this page only.
  }
  showMotion(moving);
}
