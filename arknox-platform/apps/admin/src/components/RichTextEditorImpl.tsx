import {
  Heading02Icon,
  Heading03Icon,
  LeftToRightListBulletIcon,
  LeftToRightListNumberIcon,
  Link01Icon,
  ParagraphIcon,
  QuoteUpIcon,
  Redo02Icon,
  TextBoldIcon,
  TextItalicIcon,
  TextUnderlineIcon,
  Undo02Icon,
} from '@hugeicons/core-free-icons'
import { CharacterCount } from '@tiptap/extensions'
import { EditorContent, useEditor, useEditorState, type Editor } from '@tiptap/react'
import StarterKit from '@tiptap/starter-kit'
import { useEffect, useId, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Field } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Popover, PopoverPopup, PopoverTrigger } from '@/components/ui/popover'
import { Toggle } from '@/components/ui/toggle'
import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from '@/components/ui/toolbar'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { allowedLink, sanitizeHtml } from '../richText'
import { Icon } from './Icon'

export type RichTextEditorProps = {
  label: string
  value: string
  onValueChange: (html: string) => void
  required?: boolean
  maxLength?: number
  hint?: string
  error?: string
}

export default function RichTextEditorImpl({ label, value, onValueChange, required, maxLength, hint, error }: RichTextEditorProps) {
  const id = useId()
  const root = useRef<HTMLDivElement>(null)
  // Whether an empty text is worth a remark: once it held something, or the form was sent.
  const [touched, setTouched] = useState(!!value)
  const missing = required && touched && !value
  const problem = missing ? m.field_required() : error

  const editor = useEditor({
    extensions: [
      StarterKit.configure({
        heading: { levels: [2, 3] },
        code: false,
        codeBlock: false,
        strike: false,
        horizontalRule: false,
        trailingNode: false,
        link: { openOnClick: false, defaultProtocol: 'https', isAllowedUri: allowedLink },
      }),
      CharacterCount.configure({ limit: maxLength }),
    ],
    content: sanitizeHtml(value),
    textDirection: 'auto',
    editorProps: {
      attributes: {
        class: 'rich-text min-h-32 px-3 py-2 outline-none',
        role: 'textbox',
        'aria-multiline': 'true',
        'aria-labelledby': `${id}-label`,
        'aria-describedby': `${id}-note`,
        ...(required && { 'aria-required': 'true' }),
        ...(problem && { 'aria-invalid': 'true' }),
      },
    },
    onUpdate: ({ editor }) => {
      const html = editor.getText().trim() ? editor.getHTML() : ''
      if (html) setTouched(true)
      onValueChange(html)
    },
  })

  useEffect(() => {
    const form = root.current?.closest('form')
    if (!required || !form) return
    const show = () => setTouched(true)
    form.addEventListener('submit', show, true)
    return () => form.removeEventListener('submit', show, true)
  }, [required])

  return (
    <div ref={root} className="flex w-full flex-col gap-2">
      <span id={`${id}-label`} className="font-medium text-base/4.5 sm:text-sm/4" onClick={() => editor.commands.focus()}>
        {label}
      </span>
      <div
        className="rounded-lg border border-input bg-background shadow-xs/5 focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/24 data-invalid:border-destructive/36 dark:bg-input/32"
        data-invalid={!!problem || undefined}
      >
        <Tools editor={editor} />
        <EditorContent editor={editor} className="max-h-96 overflow-y-auto text-base sm:text-sm" />
      </div>
      {required && (
        // The editor is no form control, so this stands in for it: the form stops while the text is
        // missing and puts the focus here, which passes it on.
        <Field name={id} className="sr-only">
          <Input required tabIndex={-1} aria-hidden="true" value={value ? 'x' : ''} onChange={() => {}} onFocus={() => editor.commands.focus()} />
        </Field>
      )}
      <div id={`${id}-note`} className="flex items-start justify-between gap-3 text-xs">
        <span className={problem ? 'text-destructive-foreground' : 'text-muted-foreground'}>{problem ?? hint}</span>
        {maxLength && <Count editor={editor} limit={maxLength} />}
      </div>
    </div>
  )
}

function Count({ editor, limit }: { editor: Editor; limit: number }) {
  const count = useEditorState({ editor, selector: ({ editor }) => editor.state.doc.textBetween(0, editor.state.doc.content.size, '', '\n').length })
  return (
    <span className="ms-auto shrink-0 text-muted-foreground tabular-nums">
      {m.editor_count({ count: formatNumber(count), limit: formatNumber(limit) })}
    </span>
  )
}

function Tools({ editor }: { editor: Editor }) {
  const state = useEditorState({
    editor,
    selector: ({ editor }) => ({
      paragraph: editor.isActive('paragraph') && !editor.isActive('blockquote') && !editor.isActive('listItem'),
      h2: editor.isActive('heading', { level: 2 }),
      h3: editor.isActive('heading', { level: 3 }),
      bold: editor.isActive('bold'),
      italic: editor.isActive('italic'),
      underline: editor.isActive('underline'),
      bulletList: editor.isActive('bulletList'),
      orderedList: editor.isActive('orderedList'),
      blockquote: editor.isActive('blockquote'),
      undo: editor.can().undo(),
      redo: editor.can().redo(),
    }),
  })
  const chain = () => editor.chain().focus()

  const tool = (name: string, icon: typeof Undo02Icon, pressed: boolean, run: () => void) => (
    <ToolbarButton render={<Toggle size="sm" pressed={pressed} onPressedChange={run} />} aria-label={name} title={name}>
      <Icon icon={icon} />
    </ToolbarButton>
  )
  const action = (name: string, icon: typeof Undo02Icon, enabled: boolean, run: () => void) => (
    <ToolbarButton render={<Button size="icon-sm" variant="ghost" />} aria-label={name} title={name} disabled={!enabled} onClick={run}>
      <Icon icon={icon} />
    </ToolbarButton>
  )

  return (
    <Toolbar aria-label={m.editor_toolbar()} className="flex-wrap gap-1 rounded-none rounded-t-[calc(var(--radius-lg)-1px)] border-0 border-b bg-muted/40">
      <ToolbarGroup aria-label={m.editor_blocks()}>
        {tool(m.editor_paragraph(), ParagraphIcon, state.paragraph, () => chain().setParagraph().run())}
        {tool(m.editor_heading(), Heading02Icon, state.h2, () => chain().toggleHeading({ level: 2 }).run())}
        {tool(m.editor_subheading(), Heading03Icon, state.h3, () => chain().toggleHeading({ level: 3 }).run())}
      </ToolbarGroup>
      <ToolbarSeparator orientation="vertical" className="max-sm:hidden" />
      <ToolbarGroup aria-label={m.editor_format()}>
        {tool(m.editor_bold(), TextBoldIcon, state.bold, () => chain().toggleBold().run())}
        {tool(m.editor_italic(), TextItalicIcon, state.italic, () => chain().toggleItalic().run())}
        {tool(m.editor_underline(), TextUnderlineIcon, state.underline, () => chain().toggleUnderline().run())}
        <LinkTool editor={editor} />
      </ToolbarGroup>
      <ToolbarSeparator orientation="vertical" className="max-sm:hidden" />
      <ToolbarGroup aria-label={m.editor_lists()}>
        {tool(m.editor_bullet_list(), LeftToRightListBulletIcon, state.bulletList, () => chain().toggleBulletList().run())}
        {tool(m.editor_numbered_list(), LeftToRightListNumberIcon, state.orderedList, () => chain().toggleOrderedList().run())}
        {tool(m.editor_quote(), QuoteUpIcon, state.blockquote, () => chain().toggleBlockquote().run())}
      </ToolbarGroup>
      <ToolbarGroup aria-label={m.editor_history()} className="ms-auto">
        {action(m.editor_undo(), Undo02Icon, state.undo, () => chain().undo().run())}
        {action(m.editor_redo(), Redo02Icon, state.redo, () => chain().redo().run())}
      </ToolbarGroup>
    </Toolbar>
  )
}

function LinkTool({ editor }: { editor: Editor }) {
  const [open, setOpen] = useState(false)
  const [url, setUrl] = useState('')
  const [invalid, setInvalid] = useState(false)
  const active = useEditorState({ editor, selector: ({ editor }) => editor.isActive('link') })

  function change(next: boolean) {
    setOpen(next)
    setInvalid(false)
    if (next) setUrl(editor.getAttributes('link').href ?? '')
  }

  function apply() {
    const href = url.trim()
    if (!allowedLink(href)) return setInvalid(true)
    const chain = editor.chain().focus().extendMarkRange('link')
    if (editor.state.selection.empty && !active) chain.insertContent({ type: 'text', text: href, marks: [{ type: 'link', attrs: { href } }] }).run()
    else chain.setLink({ href }).run()
    change(false)
  }

  return (
    <Popover open={open} onOpenChange={change}>
      <PopoverTrigger
        render={<ToolbarButton render={<Toggle size="sm" pressed={active} />} aria-label={m.editor_link()} title={m.editor_link()} />}
      >
        <Icon icon={Link01Icon} />
      </PopoverTrigger>
      <PopoverPopup className="w-72">
        <div className="flex flex-col gap-3">
          <label className="flex flex-col gap-1.5 text-sm">
            {m.editor_link_url()}
            <Input
              dir="ltr"
              type="url"
              value={url}
              aria-invalid={invalid || undefined}
              placeholder="https://"
              onChange={(event) => setUrl(event.target.value)}
              onKeyDown={(event) => {
                if (event.key !== 'Enter') return
                event.preventDefault()
                apply()
              }}
            />
          </label>
          {invalid && (
            <p role="alert" className="text-destructive-foreground text-xs">
              {m.editor_link_invalid()}
            </p>
          )}
          <div className="flex justify-end gap-2">
            {active && (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  editor.chain().focus().extendMarkRange('link').unsetLink().run()
                  change(false)
                }}
              >
                {m.editor_link_remove()}
              </Button>
            )}
            <Button size="sm" onClick={apply}>
              {m.editor_link_apply()}
            </Button>
          </div>
        </div>
      </PopoverPopup>
    </Popover>
  )
}
