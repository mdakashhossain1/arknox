import { FormDialog } from '../../components/FormDialog'
import { activityApi, type ActivityMonth } from '../../data'
import { formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { monthLabel } from './labels'

type Props = { month: ActivityMonth; live: boolean; opener?: Element; onClose: () => void; onDone: () => void }

/** Archive now needs no code: the file is checked before any row goes, and a live month only gets a copy. */
export function ArchiveDialog({ month, live, opener, onClose, onDone }: Props) {
  const name = monthLabel(month.month)
  return (
    <FormDialog
      title={live ? m.log_copy_title({ month: name }) : m.log_archive_title({ month: name })}
      description={live ? m.log_copy_text() : m.log_archive_text()}
      submitLabel={live ? m.log_action_copy() : m.log_action_archive()}
      done={live ? m.log_copy_started() : m.log_archive_started()}
      opener={opener}
      onClose={onClose}
      onSubmit={async () => {
        try {
          await activityApi.archive(month.month)
        } catch (error) {
          onDone()
          throw error
        }
        onDone()
      }}
    >
      <p className="text-sm tabular-nums">{m.log_archive_rows({ count: formatNumber(month.rowsHeld) })}</p>
    </FormDialog>
  )
}
