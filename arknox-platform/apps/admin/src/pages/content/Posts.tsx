import { Add01Icon, Delete02Icon, News01Icon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { SearchInput } from '../../components/SearchInput'
import { EmptyState, LoadFailure } from '../../components/states'
import { contentApi, postStatuses, type PostStatus, type PostSummary } from '../../data/contentApi'
import { formatDate, formatDateTime } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { useParamsUpdate } from '../../useParamsUpdate'
import { announce, languageName, SiteNotice } from './shared'

export const statusLabel: Record<PostStatus, () => string> = {
  draft: m.content_status_draft,
  scheduled: m.content_status_scheduled,
  published: m.content_status_published,
}

export function PostStatusBadge({ status }: { status: PostStatus }) {
  const variant = { draft: 'secondary', scheduled: 'info', published: 'success' } as const
  return <Badge variant={variant[status]}>{statusLabel[status]()}</Badge>
}

export function Posts() {
  const navigate = useNavigate()
  const { params, update } = useParamsUpdate()
  const [action, setAction] = useState<Action>()
  const status = postStatuses.find((value) => value === params.get('status'))
  const q = params.get('q') ?? ''
  const filter = { status, q }
  const { data, error, reload } = useLoad(() => contentApi.posts(filter), JSON.stringify(filter))

  const remove = (post: PostSummary) =>
    setAction({
      title: m.content_post_delete({ title: post.title }),
      description: post.status === 'published' ? m.content_post_delete_live() : m.content_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await contentApi.removePost(post.pid)).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <SiteNotice deployHook={data?.deployHook} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <Tabs value={status ?? 'all'} onValueChange={(next) => update({ status: next === 'all' ? undefined : String(next) })}>
          <TabsList>
            <TabsTab value="all">{m.content_status_all()}</TabsTab>
            {postStatuses.map((value) => (
              <TabsTab key={value} value={value}>
                {statusLabel[value]()}
              </TabsTab>
            ))}
          </TabsList>
        </Tabs>
        <div className="flex flex-wrap items-center gap-2">
          <SearchInput placeholder={m.content_post_search()} value={q} onChange={(next) => update({ q: next || undefined })} className="w-64" />
          <Button render={<Link to="/content/posts/new" />}>
            <Icon icon={Add01Icon} />
            {m.content_post_new()}
          </Button>
        </div>
      </div>
      {error ? (
        <LoadFailure error={error} onRetry={reload} />
      ) : !data ? (
        <Skeleton className="h-72 rounded-2xl" />
      ) : data.items.length === 0 ? (
        <Card>
          <EmptyState icon={News01Icon} title={q || status ? m.content_posts_none_found() : m.content_posts_empty()} description={q || status ? undefined : m.content_posts_empty_text()}>
            {!q && !status && (
              <Button render={<Link to="/content/posts/new" />}>
                <Icon icon={Add01Icon} />
                {m.content_post_new()}
              </Button>
            )}
          </EmptyState>
        </Card>
      ) : (
        <Table variant="card">
          <TableHeader>
            <TableRow>
              <TableHead>{m.content_post_title()}</TableHead>
              <TableHead>{m.content_status()}</TableHead>
              <TableHead className="max-md:hidden">{m.content_languages()}</TableHead>
              <TableHead className="max-md:hidden">{m.content_updated()}</TableHead>
              <TableHead className="w-10">
                <span className="sr-only">{m.content_actions()}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.items.map((post) => (
              <TableRow key={post.pid}>
                <TableCell className="max-w-96">
                  <Link to={`/content/posts/${post.pid}`} className="block truncate font-medium hover:underline">
                    {post.title}
                  </Link>
                  <bdi dir="ltr" className="block truncate text-muted-foreground text-xs">
                    /blog/post/{post.slug}
                  </bdi>
                </TableCell>
                <TableCell>
                  <div className="flex flex-col items-start gap-1">
                    <PostStatusBadge status={post.status} />
                    {post.status === 'scheduled' && post.publishAt && <span className="text-muted-foreground text-xs">{formatDateTime(post.publishAt)}</span>}
                  </div>
                </TableCell>
                <TableCell className="max-md:hidden">
                  <div className="flex flex-wrap gap-1">
                    {post.languages.map((code) => (
                      <Badge key={code} variant="outline" size="sm">
                        {languageName(code)}
                      </Badge>
                    ))}
                  </div>
                </TableCell>
                <TableCell className="text-muted-foreground max-md:hidden">{formatDate(post.updatedAt)}</TableCell>
                <TableCell>
                  <RowMenu name={post.title}>
                    <MenuItem onClick={() => void navigate(`/content/posts/${post.pid}`)}>
                      <Icon icon={PencilEdit02Icon} />
                      {m.edit()}
                    </MenuItem>
                    <MenuItem variant="destructive" onClick={() => remove(post)}>
                      <Icon icon={Delete02Icon} />
                      {m.content_delete()}
                    </MenuItem>
                  </RowMenu>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
