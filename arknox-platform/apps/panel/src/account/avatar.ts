import { ApiError, type User } from '../api'
import { m } from '../paraglide/messages'

export const AVATAR_MAX_BYTES = 2 * 1024 * 1024
const MAX_SIDE = 1024
const accepted = ['image/png', 'image/jpeg']

export class AvatarError extends Error {}

function encode(canvas: HTMLCanvasElement, type: string, quality?: number) {
  return new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, type, quality))
}

/**
 * The photo as it is sent: turned the way the camera held it, scaled to at most 1,024 pixels
 * a side and encoded again, which leaves the camera's metadata behind (the server removes it
 * too). Where the browser cannot draw it, the file goes as it is and the server decides.
 */
export async function preparePhoto(file: File): Promise<Blob> {
  if (!accepted.includes(file.type)) throw new AvatarError(m.avatar_wrong_type())
  let photo: Blob = file
  try {
    if (typeof createImageBitmap === 'function') {
      const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' })
      const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height))
      const canvas = document.createElement('canvas')
      canvas.width = Math.max(1, Math.round(bitmap.width * scale))
      canvas.height = Math.max(1, Math.round(bitmap.height * scale))
      const context = canvas.getContext('2d')
      if (context) {
        context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
        let drawn = await encode(canvas, file.type, 0.9)
        // A large PNG photo is smaller as a JPEG.
        if (drawn && drawn.size > AVATAR_MAX_BYTES) drawn = await encode(canvas, 'image/jpeg', 0.85)
        if (drawn) photo = drawn
      }
      bitmap.close()
    }
  } catch {
    photo = file
  }
  if (photo.size > AVATAR_MAX_BYTES) throw new AvatarError(m.avatar_too_large())
  return photo
}

function avatarMessage(status: number, code: string | undefined) {
  if (code === 'file_type') return m.avatar_wrong_type()
  if (code === 'file_too_large' || status === 413) return m.avatar_too_large()
  if (code === 'too_many_attempts' || status === 429) return m.error_try_later()
  if (status === 401) return m.error_session()
  return m.error_generic()
}

/** Stores a new profile photo, or removes it with `null`. */
export async function saveAvatar(photo: Blob | null): Promise<User> {
  let body: FormData | undefined
  if (photo) {
    body = new FormData()
    body.append('file', photo, photo.type === 'image/png' ? 'photo.png' : 'photo.jpg')
  }
  let response: Response
  try {
    response = await fetch('/api/v1/auth/current/avatar', { method: photo ? 'PUT' : 'DELETE', body })
  } catch {
    throw new ApiError(0, m.error_network())
  }
  const data = await response.json().catch(() => null)
  if (!response.ok) {
    const code = typeof data?.error === 'string' ? data.error : undefined
    throw new ApiError(response.status, avatarMessage(response.status, code), code)
  }
  return data as User
}

/** The photo as an object URL for an `<img>`; the API sends it only to its owner. */
export async function loadAvatar(): Promise<string | null> {
  if (typeof URL.createObjectURL !== 'function') return null
  const response = await fetch('/api/v1/auth/current/avatar')
  if (!response.ok) return null
  const blob = await response.blob()
  return blob.size ? URL.createObjectURL(blob) : null
}
