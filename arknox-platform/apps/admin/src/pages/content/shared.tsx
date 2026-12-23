import { ArrowDown01Icon, ArrowUp01Icon, Delete02Icon, Image01Icon, InformationCircleIcon, Upload01Icon } from '@hugeicons/core-free-icons'
import { useId, useRef, useState, type ReactNode } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { Icon } from '../../components/Icon'
import { contentApi, contentImageUrl, type SiteUpdate } from '../../data/contentApi'
import { textLanguages, type TextLanguage } from '../../data'
import { fileProblem, fileRuleHint, fileRules, acceptOf } from '../../files'
import { errorText } from '../../labels'
import { languages } from '../../languages'
import { m } from '../../paraglide/messages'
import { useInvalidTab } from '../../useInvalidTab'
import { errorCode } from '../../useLoad'

/** Tells staff, after a change, when the website shows it. */
export function announce(update: SiteUpdate, title: string = m.saved()) {
  const description = {
    unchanged: undefined,
    started: m.content_site_started(),
    failed: m.content_site_failed(),
    next_build: m.content_site_next_build(),
  }[update]
  toastManager.add({ type: update === 'failed' ? 'warning' : 'success', title, description })
}

/** Shown on each Content tab when no deploy hook is set. */
export function SiteNotice({ deployHook }: { deployHook?: boolean }) {
  if (deployHook !== false) return null
  return (
    <Alert variant="info">
      <Icon icon={InformationCircleIcon} />
      <AlertDescription>{m.content_no_hook()}</AlertDescription>
    </Alert>
  )
}

export const languageName = (code: TextLanguage) => languages.find((item) => item.value === code)?.label ?? code

/**
 * One tab per language. English is required; another language is optional, shows English
 * when left empty, and must be written by a person, never machine-translated.
 */
export function LanguageTabs({ filled, children }: { filled: (code: TextLanguage) => boolean; children: (code: TextLanguage, needed: boolean) => ReactNode }) {
  const [language, setLanguage] = useState<TextLanguage>('en')
  const root = useInvalidTab(language, setLanguage)
  return (
    <Tabs ref={root} value={language} onValueChange={(next) => setLanguage(next as TextLanguage)}>
      <TabsList variant="underline">
        {textLanguages.map((code) => (
          <TabsTab key={code} value={code}>
            {languageName(code)}
            {code !== 'en' && filled(code) && <span className="size-1.5 rounded-full bg-success" aria-label={m.content_translated()} />}
          </TabsTab>
        ))}
      </TabsList>
      {textLanguages.map((code) => (
        <TabsPanel key={code} value={code} data-tab={code} keepMounted className="flex flex-col gap-4 pt-4">
          {code !== 'en' && <p className="text-muted-foreground text-sm">{m.content_translation_hint()}</p>}
          {children(code, code === 'en' || filled(code))}
        </TabsPanel>
      ))}
    </Tabs>
  )
}

const imageRule = fileRules.contentImage

/** An image for the website: uploaded at once, shown as a preview, removable. */
export function ImageField({ label, value, onValueChange, hint }: { label: string; value: string | null; onValueChange: (pid: string | null) => void; hint?: string }) {
  const id = useId()
  const input = useRef<HTMLInputElement>(null)
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState<string>()

  async function choose(file: File | undefined) {
    if (!file) return
    const found = fileProblem(file, imageRule)
    setProblem(found)
    if (found) return
    setBusy(true)
    try {
      onValueChange(await contentApi.uploadImage(file))
    } catch (error) {
      setProblem(errorText[errorCode(error)]())
    } finally {
      setBusy(false)
      if (input.current) input.current.value = ''
    }
  }

  return (
    <Field name={id} invalid={!!problem}>
      <FieldLabel id={`${id}-label`}>{label}</FieldLabel>
      <div className="flex w-full flex-wrap items-center gap-3">
        <div className="flex size-20 shrink-0 items-center justify-center overflow-hidden rounded-lg border bg-muted">
          {value ? <img src={contentImageUrl(value)} alt="" className="size-full object-cover" /> : <Icon icon={Image01Icon} className="text-muted-foreground" />}
        </div>
        <div className="flex flex-wrap gap-2">
          <Button type="button" variant="outline" size="sm" loading={busy} aria-describedby={`${id}-hint`} onClick={() => input.current?.click()}>
            <Icon icon={Upload01Icon} />
            {value ? m.content_image_replace() : m.content_image_choose()}
          </Button>
          {value && (
            <Button type="button" variant="ghost" size="sm" onClick={() => onValueChange(null)}>
              <Icon icon={Delete02Icon} />
              {m.remove()}
            </Button>
          )}
        </div>
      </div>
      <input ref={input} type="file" className="sr-only" tabIndex={-1} aria-hidden="true" accept={acceptOf(imageRule)} onChange={(event) => void choose(event.target.files?.[0])} />
      {problem && (
        <p role="alert" className="text-destructive-foreground text-xs">
          {problem}
        </p>
      )}
      <FieldDescription id={`${id}-hint`}>
        {hint && <span className="block">{hint}</span>}
        {fileRuleHint(imageRule)}
      </FieldDescription>
    </Field>
  )
}

export function ShownBadge({ shown }: { shown: boolean }) {
  return <Badge variant={shown ? 'success' : 'secondary'}>{shown ? m.content_shown() : m.content_hidden()}</Badge>
}

/** The list with the item at `index` moved one place up (-1) or down (+1). */
export function moved<T>(list: T[], index: number, step: -1 | 1): T[] {
  const next = [...list]
  const target = index + step
  if (target < 0 || target >= next.length) return list
  ;[next[index], next[target]] = [next[target]!, next[index]!]
  return next
}

/** Up and down buttons that put a row in order. */
export function OrderButtons({ name, index, count, onMove, disabled }: { name: string; index: number; count: number; onMove: (step: -1 | 1) => void; disabled?: boolean }) {
  return (
    <div className="flex shrink-0 flex-col">
      <Button type="button" variant="ghost" size="icon-xs" aria-label={m.content_move_up({ name })} disabled={disabled || index === 0} onClick={() => onMove(-1)}>
        <Icon icon={ArrowUp01Icon} />
      </Button>
      <Button type="button" variant="ghost" size="icon-xs" aria-label={m.content_move_down({ name })} disabled={disabled || index === count - 1} onClick={() => onMove(1)}>
        <Icon icon={ArrowDown01Icon} />
      </Button>
    </div>
  )
}

/** Runs a reorder, tells staff the outcome and reloads. */
export async function reorder(run: () => Promise<{ site: SiteUpdate }>, reload: () => void) {
  try {
    announce((await run()).site, m.content_order_saved())
  } catch (error) {
    toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
  }
  reload()
}
