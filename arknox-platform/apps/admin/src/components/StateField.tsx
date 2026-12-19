import { indianStates } from '../data/regions'
import { formatState } from '../format'
import { m } from '../paraglide/messages'
import { SelectField } from './SelectField'
import { TextField } from './TextField'

type Props = { country: string; value: string; onValueChange: (value: string) => void }

export function StateField({ country, value, onValueChange }: Props) {
  return country === 'IN' ? (
    <SelectField
      name="state"
      label={m.state()}
      value={value}
      onValueChange={onValueChange}
      items={[{ value: '', label: m.state_choose() }, ...indianStates.map((code) => ({ value: code, label: formatState(code) }))]}
    />
  ) : (
    <TextField name="state" label={m.state()} dir="auto" value={value} onValueChange={onValueChange} />
  )
}
