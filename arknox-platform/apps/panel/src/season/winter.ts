// Gentle snowfall: about two fifths of the website's snow, and nothing that reacts to the pointer.
import type { Ground, Scene, Stage } from './stage'

type Flake = { x: number; y: number; z: number; turn: number; spin: number; phase: number; size: number; art: HTMLCanvasElement }

const TURN = Math.PI * 2
const ART = 26
const between = (low: number, high: number) => low + Math.random() * (high - low)

function art(draw: (g: Ground) => void) {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = ART * 2
  const g = canvas.getContext('2d')
  if (!g) return canvas
  g.scale(2, 2)
  g.translate(ART / 2, ART / 2)
  draw(g)
  return canvas
}

const crystal = (color: string, twigs: [number, number][]) =>
  art((g) => {
    g.strokeStyle = color
    g.lineWidth = 1.5
    g.lineCap = 'round'
    for (let arm = 0; arm < 6; arm++) {
      g.beginPath()
      g.moveTo(0, 0)
      g.lineTo(0, -11)
      for (const [at, length] of twigs) {
        for (const side of [-1, 1]) {
          g.moveTo(0, -at)
          g.lineTo(side * length, -at - length * 0.7)
        }
      }
      g.stroke()
      g.rotate(TURN / 6)
    }
  })

export function winter(stage: Stage): Scene {
  const ink = stage.dark ? '#d8e6fb' : '#7f9fc8'
  const dot = art((g) => {
    g.beginPath()
    g.arc(0, 0, 4, 0, TURN)
    g.fillStyle = stage.dark ? '#e6effc' : '#a4bfe0'
    g.fill()
  })
  const arts = [crystal(ink, [[5, 4], [8, 2.6]]), crystal(ink, [[6.5, 4]]), dot, dot, dot]
  const strength = stage.dark ? 0.65 : 0.8

  const fresh = (anywhere: boolean): Flake => {
    const z = between(0.35, 1)
    return {
      x: between(-30, stage.width + 30),
      y: anywhere ? between(0, stage.height) : between(-60, -20),
      z,
      turn: between(0, TURN),
      spin: between(-1, 1),
      phase: between(0, TURN),
      size: 0.45 + 0.4 * z,
      art: arts[Math.floor(Math.random() * arts.length)],
    }
  }
  const count = Math.round(Math.min(60, (stage.width * stage.height) / 17500) * stage.amount)
  const flakes = Array.from({ length: count }, () => fresh(true))

  return {
    step(seconds) {
      flakes.forEach((flake, i) => {
        flake.x += Math.sin(stage.time * 0.9 + flake.phase) * 14 * flake.z * seconds
        flake.y += 62 * (0.4 + 0.6 * flake.z) * seconds
        flake.turn += flake.spin * seconds
        if (flake.y > stage.height + 24) flakes[i] = fresh(false)
      })
    },

    draw(g) {
      for (const flake of flakes) {
        const size = ART * flake.size
        g.save()
        g.globalAlpha = (0.45 + 0.55 * flake.z) * strength
        g.translate(flake.x, flake.y)
        g.rotate(flake.turn)
        g.drawImage(flake.art, -size / 2, -size / 2, size, size)
        g.restore()
      }
    },
  }
}
