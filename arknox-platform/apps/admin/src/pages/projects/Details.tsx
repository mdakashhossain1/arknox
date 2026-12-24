import { Link } from 'react-router'
import { Card } from '@/components/ui/card'
import { FormCard } from '../../components/FormCard'
import { RichTextEditor } from '../../components/RichTextEditor'
import { TextField } from '../../components/TextField'
import { api, type Project } from '../../data'
import { formatDate, formatRate, projectCreator } from '../../format'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'

export function Details({ project, reload }: { project: Project; reload: () => void }) {
  const { draft, set, dirty, commit } = useDraft({ name: project.name, description: project.description })
  const facts = [
    {
      label: m.column_client(),
      value: (
        <Link to={`/clients/${project.client.pid}`} className="hover:underline">
          {project.client.name}
        </Link>
      ),
    },
    { label: m.client_email(), value: <bdi dir="ltr">{project.client.email}</bdi> },
    { label: m.currency(), value: project.currency },
    { label: m.tax(), value: formatRate(project.taxRate) },
    { label: m.column_created(), value: formatDate(project.createdAt) },
    { label: m.column_by(), value: projectCreator(project) },
    ...(project.quotation
      ? [
          {
            label: m.quote_label(),
            value: (
              <Link to={`/sales/quotations/${project.quotation.pid}`} className="hover:underline">
                <bdi dir="ltr">{project.quotation.number}</bdi>
              </Link>
            ),
          },
        ]
      : []),
  ]

  return (
    <div className="flex flex-col gap-4">
      <Card className="overflow-hidden">
        <dl className="grid gap-px bg-border sm:grid-cols-2 xl:grid-cols-3">
          {facts.map((fact) => (
            <div key={fact.label} className="flex min-w-0 flex-col gap-1 bg-card px-5 py-4">
              <dt className="text-muted-foreground text-xs">{fact.label}</dt>
              <dd className="truncate font-semibold text-sm">{fact.value}</dd>
            </div>
          ))}
        </dl>
      </Card>
      <FormCard
        title={m.project_details()}
        description={m.project_details_hint()}
        dirty={dirty}
        onSave={async () => {
          const next = { name: draft.name.trim(), description: draft.description.trim() }
          await api.saveProjectDetails(project.pid, next)
          commit(next, draft)
          reload()
        }}
      >
        {/* A store order's bill is named after the order everywhere. */}
        {!project.storeOrder && (
          <TextField name="name" label={m.project_name()} required pattern=".*\S.*" value={draft.name} onValueChange={(name) => set({ name })} />
        )}
        <RichTextEditor
          label={m.project_description()}
          value={draft.description}
          onValueChange={(description) => set({ description })}
        />
      </FormCard>
    </div>
  )
}
