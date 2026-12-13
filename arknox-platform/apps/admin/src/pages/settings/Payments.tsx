import { ArrowDown01Icon, ArrowUp01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import { useEffect, useRef } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { toastManager } from '@/components/ui/toast'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { MethodName } from '../../components/MethodName'
import { SecretField } from '../../components/SecretField'
import { Section } from '../../components/Section'
import { SelectField } from '../../components/SelectField'
import { api, gatewayRegions, type Gateway, type GatewayId, type GatewayRegion, type Settings } from '../../data'
import { formatList } from '../../format'
import { gateways, type GatewayDefinition } from '../../gateways'
import { errorText, paymentMethodLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { useCodeSave } from '../../useCodeSave'
import { useDraft } from '../../useDraft'
import { errorCode } from '../../useLoad'

type Props = { settings: Settings; reload: () => void }

const regionLabel = { domestic: m.gateway_domestic, international: m.gateway_international }

function stateOf(settings: Settings, id: GatewayId): Gateway {
  return settings.gateways.find((gateway) => gateway.id === id) ?? { id, on: false, mode: 'test', international: false, secrets: {} }
}

function orderOf(settings: Settings, region: GatewayRegion) {
  const capable = gateways.filter((gateway) => gateway[region]).map((gateway) => gateway.id)
  const saved = settings.gatewayOrder[region].filter((id) => capable.includes(id))
  return [...saved, ...capable.filter((id) => !saved.includes(id))]
}

export function Payments({ settings, reload }: Props) {
  return (
    <>
      <Priority settings={settings} reload={reload} />
      {gateways.map((definition) => {
        const gateway = stateOf(settings, definition.id)
        return (
          <GatewayCard key={`${definition.id}:${JSON.stringify(gateway)}`} definition={definition} gateway={gateway} reload={reload} />
        )
      })}
    </>
  )
}

function Priority({ settings, reload }: Props) {
  const moved = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    const button = moved.current
    moved.current = null
    const target = button?.disabled ? button.parentElement?.querySelector<HTMLButtonElement>('button:not(:disabled)') : button
    target?.focus()
  }, [settings])

  async function move(button: HTMLButtonElement, region: GatewayRegion, index: number, step: number) {
    moved.current = button
    const order = orderOf(settings, region)
    const [item] = order.splice(index, 1)
    order.splice(index + step, 0, item!)
    try {
      await api.saveGatewayOrder(region, order)
      toastManager.add({ type: 'success', title: m.saved() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  const unavailable = (region: GatewayRegion, id: GatewayId) => {
    const gateway = stateOf(settings, id)
    if (!gateway.on) return m.gateway_off()
    if (region === 'international' && !gateway.international) return m.gateway_no_international()
  }

  return (
    <Section title={m.gateway_order_title()} description={m.gateway_fallback()}>
      <CardPanel className="grid gap-4 @3xl:grid-cols-2">
        {gatewayRegions.map((region) => (
          <div key={region} className="flex flex-col gap-2">
            <h3 className="font-medium text-sm">{regionLabel[region]()}</h3>
            <ol className="divide-y rounded-xl border">
              {orderOf(settings, region).map((id, index, order) => (
                <li key={id} className="flex items-center gap-2 py-2 ps-3 pe-2">
                  <div className="flex min-w-0 flex-1 flex-wrap items-center gap-2">
                    <span className="font-medium text-sm">
                      <MethodName method={id} />
                    </span>
                    {index === 0 && (
                      <Badge size="sm" variant="info">
                        <Icon icon={Tick02Icon} />
                        {m.gateway_first()}
                      </Badge>
                    )}
                    {unavailable(region, id) && (
                      <Badge size="sm" variant="secondary">
                        {unavailable(region, id)}
                      </Badge>
                    )}
                  </div>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    disabled={index === 0}
                    aria-label={m.gateway_move_up({ name: paymentMethodLabel[id](), region: regionLabel[region]() })}
                    onClick={(event) => void move(event.currentTarget, region, index, -1)}
                  >
                    <Icon icon={ArrowUp01Icon} />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    disabled={index === order.length - 1}
                    aria-label={m.gateway_move_down({ name: paymentMethodLabel[id](), region: regionLabel[region]() })}
                    onClick={(event) => void move(event.currentTarget, region, index, 1)}
                  >
                    <Icon icon={ArrowDown01Icon} />
                  </Button>
                </li>
              ))}
            </ol>
          </div>
        ))}
      </CardPanel>
    </Section>
  )
}

function GatewayCard({ definition, gateway, reload }: { definition: GatewayDefinition; gateway: Gateway; reload: () => void }) {
  const { draft, set, dirty } = useDraft<{ on: boolean; mode: Gateway['mode']; international: boolean; secrets: Record<string, string> }>({
    on: gateway.on,
    mode: gateway.mode,
    international: gateway.international,
    secrets: {},
  })

  function setSecret(key: string, value: string | undefined) {
    const secrets = { ...draft.secrets }
    if (value === undefined) delete secrets[key]
    else secrets[key] = value
    set({ secrets })
  }

  const [ask, dialog] = useCodeSave()

  return (
    <>
      <FormCard
        title={<MethodName method={gateway.id} />}
        description={gateway.on ? (gateway.mode === 'live' ? m.gateway_is_live() : m.gateway_is_test()) : m.gateway_is_off()}
        dirty={dirty}
        onSave={() =>
          ask(async (code) => {
            await api.saveGateway(gateway.id, draft, code)
            reload()
          })
        }
      >
        <p className="text-muted-foreground text-sm">
          {definition.currencies === 'any'
            ? m.gateway_currencies_any()
            : m.gateway_currencies({ list: formatList(definition.currencies) })}
        </p>
        <div className="grid gap-x-10 gap-y-4 @xl:grid-cols-2">
          <Label className="flex items-center justify-between gap-4">
            {m.gateway_enabled()}
            <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
          </Label>
          {definition.international && (
            <Label className="flex items-center justify-between gap-4">
              {m.gateway_accept_international()}
              <Switch checked={draft.international} onCheckedChange={(international) => set({ international })} />
            </Label>
          )}
        </div>
        <SelectField
          name="mode"
          label={m.gateway_mode()}
          className="sm:max-w-56"
          value={draft.mode}
          onValueChange={(mode) => set({ mode })}
          items={[
            { value: 'test', label: m.gateway_test() },
            { value: 'live', label: m.gateway_live() },
          ]}
        />
        <div className="grid items-start gap-5 @2xl:grid-cols-2">
          {definition.fields.map((field) => {
            const secret = gateway.secrets[field.key] ?? { set: false }
            return (
              <SecretField
                key={field.key}
                name={field.key}
                label={field.label()}
                secret={secret}
                value={draft.secrets[field.key]}
                required={draft.on && !secret.set}
                onValueChange={(value) => setSecret(field.key, value)}
              />
            )
          })}
        </div>
      </FormCard>
      {dialog}
    </>
  )
}
