import DOMPurify from 'dompurify'

export function richText(html: string) {
  const body = DOMPurify.sanitize(html, {
    ALLOWED_TAGS: ['p', 'h2', 'h3', 'strong', 'em', 'u', 'ul', 'ol', 'li', 'blockquote', 'a', 'br'],
    ALLOWED_ATTR: ['href', 'dir', 'rel', 'target'],
    ADD_URI_SAFE_ATTR: ['dir', 'rel', 'target'],
    ALLOWED_URI_REGEXP: /^(?:https:|mailto:)/i,
    RETURN_DOM: true,
  }) as HTMLElement
  for (const link of body.querySelectorAll('a')) link.setAttribute('rel', 'noopener noreferrer')
  const safe = body.innerHTML
  for (const block of body.querySelectorAll('p, h2, h3, li, blockquote, br')) block.after('\n')
  const text = (body.textContent ?? '').replace(/\n{2,}/g, '\n').trim()
  return { html: safe, text }
}
