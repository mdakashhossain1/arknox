import DOMPurify from 'dompurify'

export const allowedLink = (url: string) => /^(?:https:|mailto:)/i.test(url)

DOMPurify.addHook('afterSanitizeAttributes', (node) => {
  if (node.tagName === 'A') node.setAttribute('rel', 'noopener noreferrer')
})

export function sanitizeHtml(html: string) {
  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS: ['p', 'h2', 'h3', 'strong', 'em', 'u', 'ul', 'ol', 'li', 'blockquote', 'a', 'br'],
    ALLOWED_ATTR: ['href', 'dir', 'rel', 'target'],
    ADD_URI_SAFE_ATTR: ['dir', 'rel', 'target'],
    ALLOWED_URI_REGEXP: /^(?:https:|mailto:)/i,
  })
}
