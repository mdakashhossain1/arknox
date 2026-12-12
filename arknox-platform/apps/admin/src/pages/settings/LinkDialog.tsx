import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Field, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Switch } from '@/components/ui/switch'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../../auth/AuthLayout'
import { useSubmit } from '../../auth/useSubmit'
import { TextField } from '../../components/TextField'
import { api, socialPlatforms, type SocialLink, type SocialPlatform } from '../../data'
import { m } from '../../paraglide/messages'
import { platformName } from './platforms'

const platforms = socialPlatforms.map((value) => ({ value, label: platformName[value] }))

type Props = { link?: SocialLink | 'new'; onClose: () => void; onSaved: () => void }

export function LinkDialog({ link, onClose, onSaved }: Props) {
  const [shown, setShown] = useState(link)
  if (link && link !== shown) setShown(link)

  return (
    <Dialog open={!!link} onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">
        {shown && (
          <LinkForm
            key={shown === 'new' ? 'new' : shown.pid}
            link={shown === 'new' ? undefined : shown}
            onClose={onClose}
            onSaved={onSaved}
          />
        )}
      </DialogPopup>
    </Dialog>
  )
}

function LinkForm({ link, onClose, onSaved }: { link?: SocialLink; onClose: () => void; onSaved: () => void }) {
  const [platform, setPlatform] = useState<SocialPlatform>(link?.platform ?? 'linkedin')
  const [url, setUrl] = useState(link?.url ?? '')
  const [active, setActive] = useState(link?.active ?? true)
  const { busy, error, submit } = useSubmit(async () => {
    await api.saveSocialLink({ pid: link?.pid, platform, url, active })
    toastManager.add({ type: 'success', title: m.saved() })
    onSaved()
    onClose()
  })

  return (
    <Form className="contents" onSubmit={submit}>
      <DialogHeader>
        <DialogTitle>{link ? m.link_edit() : m.link_add()}</DialogTitle>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        <AuthError error={error} />
        <Field name="platform">
          <FieldLabel>{m.link_platform()}</FieldLabel>
          <Select items={platforms} value={platform} onValueChange={(next) => setPlatform(next as SocialPlatform)}>
            <SelectTrigger>
              <SelectValue />
            </SelectTrigger>
            <SelectPopup alignItemWithTrigger={false}>
              {platforms.map((item) => (
                <SelectItem key={item.value} value={item.value}>
                  {item.label}
                </SelectItem>
              ))}
            </SelectPopup>
          </Select>
        </Field>
        <TextField
          name="url"
          label={m.link_url()}
          hint={m.link_url_hint()}
          type="url"
          pattern="https://.+"
          dir="ltr"
          required
          value={url}
          onValueChange={setUrl}
        />
        <Field name="active">
          <FieldLabel>
            <Switch checked={active} onCheckedChange={setActive} />
            {m.link_visible()}
          </FieldLabel>
        </Field>
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
        <Button type="submit" loading={busy}>
          {m.save()}
        </Button>
      </DialogFooter>
    </Form>
  )
}
