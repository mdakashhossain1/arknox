import { Alert02Icon, Download01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Label } from '@/components/ui/label'
import { DateField } from '../../components/DateField'
import { Column, FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { RichTextEditor } from '../../components/RichTextEditor'
import { TextField } from '../../components/TextField'
import { api, type Quotation, type SalesDefaults, type SendInput } from '../../data'
import { today } from '../../data/projectMath'
import { formatDueDate } from '../../format'
import { m } from '../../paraglide/messages'
import { locales, type Locale } from '../../paraglide/runtime'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { downloadPdf, downloadUnavailable } from './shared'

type Props = { quote: Quotation; defaults: SalesDefaults; onClose: () => void; onSent: () => void }

const escape = (text: string) => text.replace(/[&<>]/g, (character) => `&#${character.charCodeAt(0)};`)

export function SendDialog({ quote, defaults, onClose, onSent }: Props) {
  const staff = useStaff()
  const document = quote.draft ?? quote.versions.at(-1)!.document
  const locale = locales.find((item): item is Locale => item === document.language) ?? 'en'
  const [input, setInput] = useState<SendInput>(() => {
    const validUntil = quote.link?.expiresAt && !quote.draft ? quote.link.expiresAt : document.validUntil
    const greeting = m.quote_mail_greeting({ name: escape(quote.client.contactName) }, { locale })
    const body = m.quote_mail_body({ title: escape(document.title), date: formatDueDate(validUntil) }, { locale })
    return {
      to: quote.client.email,
      copyTo: '',
      subject: m.quote_mail_subject({ title: document.title, company: defaults.companyName }, { locale }),
      message: `<p>${greeting}</p><p>${body}</p>`,
      attachPdf: true,
      validUntil,
    }
  })
  const [message] = useState(input.message)
  const [failed, setFailed] = useState(false)
  // One Idempotency-Key per request: a change to the mail makes it a new request.
  const [key, setKey] = useState(() => crypto.randomUUID())
  const set = (changes: Partial<SendInput>) => {
    setInput((current) => ({ ...current, ...changes }))
    setKey(crypto.randomUUID())
  }
  const past = input.validUntil < today()

  return (
    <FormDialog
      wide
      title={m.quote_send_title({ name: quote.number ?? document.title })}
      submitLabel={m.quote_send()}
      done={m.quote_sent({ email: input.to })}
      blocked={!defaults.sender || past || !input.message}
      onClose={onClose}
      onSubmit={async () => {
        try {
          await api.sendQuotation(quote.pid, input, key)
        } catch (error) {
          setFailed(true)
          throw error
        }
        onSent()
      }}
    >
      {!defaults.sender && (
        <Alert variant="warning" className="col-span-full">
          <Icon icon={Alert02Icon} />
          <AlertDescription>
            <span>{m.quote_no_sender()}</span>
            {can(staff.role, 'manage_settings') && (
              <Link to="/settings/email" className="font-medium text-foreground underline">
                {m.quote_email_settings()}
              </Link>
            )}
          </AlertDescription>
        </Alert>
      )}
      <Column>
        <TextField name="to" label={m.column_to()} type="email" dir="ltr" required value={input.to} onValueChange={(to) => set({ to })} />
        <TextField name="copyTo" label={m.quote_copy_to()} type="email" multiple dir="ltr" value={input.copyTo} onValueChange={(copyTo) => set({ copyTo })} />
        {defaults.sender && (
          <p className="flex flex-col gap-1 text-sm">
            <span className="font-medium">{m.quote_from()}</span>
            <bdi className="break-all text-muted-foreground">
              {defaults.sender.fromName} &lt;{defaults.sender.fromAddress}&gt;
            </bdi>
          </p>
        )}
        <Label className="flex items-center gap-2">
          <Checkbox checked={input.attachPdf} onCheckedChange={(attachPdf) => set({ attachPdf })} />
          {m.quote_attach_pdf()}
        </Label>
        <DateField label={m.quote_link_valid_until()} value={input.validUntil} onValueChange={(validUntil) => set({ validUntil: validUntil ?? '' })} />
        {past && (
          <p role="alert" className="text-destructive-foreground text-xs">
            {m.quote_date_past()}
          </p>
        )}
        {failed && (
          <Button
            variant="outline"
            className="self-start"
            // The send may have issued the draft, so read the quotation again for its PDF.
            onClick={() => void api.quotation(quote.pid).then((fresh) => downloadPdf(fresh.versions.at(-1)?.pdfUrl), downloadUnavailable)}
          >
            <Icon icon={Download01Icon} />
            {m.download()}
          </Button>
        )}
      </Column>
      <Column>
        <TextField name="subject" label={m.quote_subject()} dir="auto" required value={input.subject} onValueChange={(subject) => set({ subject })} />
        <RichTextEditor label={m.quote_message()} value={message} onValueChange={(next) => set({ message: next })} hint={m.quote_message_hint()} required />
      </Column>
    </FormDialog>
  )
}
