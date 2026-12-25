import { Copy01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Icon } from '../../components/Icon'
import { m } from '../../paraglide/messages'
import { ImageField } from './shared'

export function BlockHelp() {
  const [pid, setPid] = useState<string | null>(null)
  const [copied, setCopied] = useState(false)
  const snippet = pid ? `[image: ${pid} | Describe the picture | Caption]` : ''
  const lines = [
    m.content_blocks_takeaways(),
    m.content_blocks_callout(),
    m.content_blocks_table(),
    m.content_blocks_chart(),
    m.content_blocks_video(),
    m.content_blocks_faq(),
    m.content_blocks_code(),
    m.content_blocks_checklist(),
    m.content_blocks_cta(),
    m.content_blocks_links(),
  ]

  async function copy() {
    await navigator.clipboard.writeText(snippet)
    setCopied(true)
  }

  return (
    <details className="rounded-lg border p-4">
      <summary className="cursor-pointer font-medium text-sm">{m.content_blocks_title()}</summary>
      <div className="mt-4 flex flex-col gap-4 text-sm">
        <p className="text-muted-foreground">{m.content_blocks_intro()}</p>
        <ul className="flex list-disc flex-col gap-2 ps-5">
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
        <ImageField label={m.content_image_block_title()} hint={m.content_image_block_hint()} value={pid} onValueChange={(next) => (setPid(next), setCopied(false))} />
        {snippet && (
          <div className="flex items-center gap-2">
            <Input readOnly dir="ltr" value={snippet} aria-label={m.content_image_block_title()} onFocus={(event) => event.currentTarget.select()} />
            <Button type="button" variant="outline" size="sm" onClick={() => void copy()}>
              <Icon icon={Copy01Icon} />
              {copied ? m.content_image_block_copied() : m.content_image_block_copy()}
            </Button>
          </div>
        )}
      </div>
    </details>
  )
}
