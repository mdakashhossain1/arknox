// The canvas a seasonal look is drawn on. A look only draws: it never moves the page, takes
// the pointer or covers the text, and it draws less on a slow device.

export type Ground = CanvasRenderingContext2D

export type Stage = {
  width: number
  height: number
  dark: boolean
  /** Share of the pieces to draw: lower on a weak device. */
  amount: number
  /** Seconds the look has been running. */
  time: number
}

export type Scene = {
  step(seconds: number): void
  draw(g: Ground): void
}

export type MakeScene = (stage: Stage) => Scene

const clamp = (value: number, low: number, high: number) => Math.max(low, Math.min(high, value))

/** Frames between speed checks, and the frame time in ms that counts as slow. */
const CHECK = 40
const SLOW = 23

export function openStage(canvas: HTMLCanvasElement, make: MakeScene) {
  const g = canvas.getContext('2d')
  if (!g) return undefined
  const root = document.documentElement
  const stage: Stage = { width: 0, height: 0, dark: false, amount: 1, time: 0 }

  let scene: Scene | undefined
  let moving = false
  let frame = 0
  let last = 0
  let ease = 0
  let frames = 0
  let spent = 0

  const paint = () => {
    g.clearRect(0, 0, stage.width, stage.height)
    scene?.draw(g)
  }

  const build = (fresh: boolean) => {
    const width = canvas.clientWidth
    const height = canvas.clientHeight
    if (!width || !height) return
    const darkNow = root.classList.contains('dark')
    const again = fresh || !scene || width !== stage.width || darkNow !== stage.dark
    Object.assign(stage, { width, height, dark: darkNow, amount: ease === 2 ? 0.55 : 1 })
    const ratio = Math.min(ease ? 1 : 1.5, devicePixelRatio || 1)
    canvas.width = Math.round(width * ratio)
    canvas.height = Math.round(height * ratio)
    g.setTransform(ratio, 0, 0, ratio, 0, 0)
    if (again) scene = make(stage)
    frames = spent = 0
    paint()
  }

  const tick = (now: number) => {
    frame = requestAnimationFrame(tick)
    const gap = now - last
    last = now
    if (gap < 200) {
      frames++
      spent += gap
    }
    if (frames === CHECK) {
      const slow = spent / frames > SLOW
      frames = spent = 0
      if (slow && ease < 2) {
        ease++
        build(ease === 2)
        return
      }
    }
    const seconds = clamp(gap / 1000, 0.001, 0.034)
    stage.time += seconds
    scene?.step(seconds)
    paint()
  }

  const run = () => {
    const go = moving && !document.hidden
    if (go && !frame) {
      last = performance.now()
      frame = requestAnimationFrame(tick)
    } else if (!go && frame) {
      cancelAnimationFrame(frame)
      frame = 0
    }
  }

  const resize = new ResizeObserver(() => build(false))
  const theme = new MutationObserver(() => build(false))
  resize.observe(canvas)
  theme.observe(root, { attributes: true, attributeFilter: ['class'] })
  document.addEventListener('visibilitychange', run)
  build(true)

  return {
    setMoving(on: boolean) {
      moving = on
      run()
    },
    close() {
      moving = false
      run()
      resize.disconnect()
      theme.disconnect()
      document.removeEventListener('visibilitychange', run)
    },
  }
}
