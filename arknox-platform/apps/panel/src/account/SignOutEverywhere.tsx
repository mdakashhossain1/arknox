import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'

export function SignOutEverywhere() {
  const { signOut } = usePanel()

  return (
    <AlertDialog>
      <AlertDialogTrigger render={<Button variant="destructive-outline" />}>{m.sign_out_everywhere()}</AlertDialogTrigger>
      <AlertDialogPopup>
        <AlertDialogHeader>
          <AlertDialogTitle>{m.sign_out_everywhere_title()}</AlertDialogTitle>
          <AlertDialogDescription>{m.sign_out_everywhere_text()}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="ghost" />}>{m.cancel()}</AlertDialogClose>
          <AlertDialogClose render={<Button variant="destructive" />} onClick={() => void signOut(true)}>
            {m.sign_out_everywhere()}
          </AlertDialogClose>
        </AlertDialogFooter>
      </AlertDialogPopup>
    </AlertDialog>
  )
}
