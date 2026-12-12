import { useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, type Organization } from '../api'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { useSubmit } from '../useSubmit'
import { NameField } from './NameField'
import { usePanel } from './panel'

export function NewOrganization({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogPopup>
        <Fields onDone={() => onOpenChange(false)} />
      </DialogPopup>
    </Dialog>
  )
}

function Fields({ onDone }: { onDone: () => void }) {
  const { organizations, setOrganizations } = usePanel()
  const navigate = useNavigate()
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const created = await api<Organization>('/organizations', 'POST', fields)
    setOrganizations([...organizations, created])
    onDone()
    navigate(`/o/${created.pid}`)
  })

  return (
    <Form className="contents" onSubmit={onSubmit}>
      <DialogHeader>
        <DialogTitle>{m.organization_new()}</DialogTitle>
        <DialogDescription>{m.organization_new_text()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-4">
        <FormError error={error} />
        <NameField label={m.organization_name()} readOnly={busy} />
      </DialogPanel>
      <DialogFooter>
        <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
        <Button type="submit" disabled={busy}>
          {busy && <Spinner aria-hidden="true" />}
          {m.organization_create()}
        </Button>
      </DialogFooter>
    </Form>
  )
}
