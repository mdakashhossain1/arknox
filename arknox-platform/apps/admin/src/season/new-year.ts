// Soft fireworks now and then, smaller and rarer than on the website.
import type { Scene, Stage } from './stage'

type Spark = { x: number; y: number; vx: number; vy: number; life: number; age: number; color: string }
type Rocket = { x: number; y: number; top: number }

const TURN = Math.PI * 2
const LIMIT = 360
const colors = [['#f25c05', '#ffb52e'], ['#d81b7a', '#ff86b8'], ['#1b8fd6', '#6cc6ff'], ['#12a08f', '#66dccb'], ['#7a4fc0', '#b596ea']]
const between = (low: number, high: number) => low + Math.random() * (high - low)

export function newYear(stage: Stage): Scene {
  const sparks: Spark[] = []
  const rockets: Rocket[] = []
  const strength = stage.dark ? 0.65 : 0.8
  let wait = 0.6
  let turn = 0

  const burst = (x: number, y: number, size: number) => {
    const pair = colors[turn++ % colors.length]
    const count = Math.round(54 * size * (0.5 + stage.amount / 2))
    for (let i = 0; i < count && sparks.length < LIMIT; i++) {
      const angle = (i / count) * TURN
      const speed = (i % 3 === 0 ? 85 : 150) * size * between(0.9, 1.08)
      sparks.push({ x, y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed, life: between(1, 1.5), age: 0, color: pair[i % 2] })
    }
  }

  const advance = (seconds: number) => {
    for (let i = sparks.length - 1; i >= 0; i--) {
      const spark = sparks[i]
      const keep = Math.exp(-1.5 * seconds)
      spark.vy = spark.vy * keep + 90 * seconds
      spark.vx *= keep
      spark.x += spark.vx * seconds
      spark.y += spark.vy * seconds
      spark.age += seconds
      if (spark.age > spark.life) sparks.splice(i, 1)
    }
  }

  burst(stage.width * 0.3, stage.height * 0.2, 0.7)
  burst(stage.width * 0.7, stage.height * 0.4, 0.8)
  advance(0.25)

  return {
    step(seconds) {
      wait -= seconds
      if (wait < 0) {
        wait = between(2.4, 4.2) / stage.amount
        rockets.push({ x: between(0.08, 0.92) * stage.width, y: stage.height, top: between(60, stage.height * 0.6) })
      }
      for (let i = rockets.length - 1; i >= 0; i--) {
        const rocket = rockets[i]
        rocket.y -= 430 * seconds
        if (rocket.y > rocket.top) continue
        burst(rocket.x, rocket.y, between(0.7, 1))
        rockets.splice(i, 1)
      }
      advance(seconds)
    },

    draw(g) {
      g.lineCap = 'round'
      g.lineWidth = 2
      g.globalAlpha = strength
      g.strokeStyle = '#f29a3c'
      for (const rocket of rockets) {
        g.beginPath()
        g.moveTo(rocket.x, rocket.y)
        g.lineTo(rocket.x, rocket.y + 20)
        g.stroke()
      }
      for (const spark of sparks) {
        g.globalAlpha = Math.max(0, 1 - (spark.age / spark.life) ** 2) * strength
        g.strokeStyle = spark.color
        g.beginPath()
        g.moveTo(spark.x, spark.y)
        g.lineTo(spark.x - spark.vx * 0.06, spark.y - spark.vy * 0.06)
        g.stroke()
      }
      g.globalAlpha = 1
    },
  }
}
