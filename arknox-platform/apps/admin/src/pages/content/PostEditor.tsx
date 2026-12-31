import { ArrowLeft01Icon } from '@hugeicons/core-free-icons'
import { useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { AuthError } from '../../auth/AuthLayout'
import { useSubmit } from '../../auth/useSubmit'
import { Icon } from '../../components/Icon'
import { PageHeader } from '../../components/PageHeader'
import { RichTextEditor } from '../../components/RichTextEditor'
import { SelectField } from '../../components/SelectField'
import { LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { UnsavedGuard } from '../../components/UnsavedGuard'
import type { TextLanguage } from '../../data'
import {
  contentApi,
  fromLocalInput,
  parseTags,
  toLocalInput,
  writtenTexts,
  type Category,
  type Post,
  type PostInput,
  type PostStatus,
  type PostText,
} from '../../data/contentApi'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { BlockHelp } from './BlockHelp'
import { PostStatusBadge, statusLabel } from './Posts'
import { announce, ImageField, LanguageTabs } from './shared'
import { DEFAULT_AUTHOR } from './defaults'

const blank: PostText = { title: '', excerpt: '', body: '', seoTitle: '', seoDescription: '' }
const filledIn = (text?: PostText) => !!text && Object.values(text).some((value) => value.replace(/<p><\/p>|<p><br><\/p>/g, '').trim())

export function PostEditor() {
  const { pid } = useParams()
  const staff = useStaff()
  if (!can(staff.role, 'manage_content')) return <NotFound />
  return <Loader key={pid ?? 'new'} pid={pid} />
}

function Loader({ pid }: { pid?: string }) {
  const post = useLoad(() => (pid ? contentApi.post(pid) : Promise.resolve(undefined)), pid ?? 'new')
  const categories = useLoad(contentApi.categories, 'categories')
  const error = post.error ?? categories.error
  if (error) return <LoadFailure error={error} onRetry={() => (post.reload(), categories.reload())} />
  if (post.loading || !categories.data) return <Skeleton className="h-[40rem] rounded-2xl" />
  return <Editor post={post.data} categories={categories.data} />
}

type Draft = Omit<PostInput, 'tags' | 'publishAt'> & { tags: string; publishAt: string; status: PostStatus }

function draftOf(post: Post | undefined, author: string): Draft {
  return {
    slug: post?.slug ?? '',
    texts: post?.texts ?? { en: { ...blank } },
    category: post?.category ?? null,
    tags: post?.tags.join(', ') ?? '',
    cover: post?.cover ?? null,
    author: post?.author ?? author,
    published: post?.published ?? false,
    publishAt: toLocalInput(post?.publishAt),
    status: post?.status ?? 'draft',
  }
}

function Editor({ post, categories }: { post?: Post; categories: Category[] }) {
  const navigate = useNavigate()
  const [saved, setSaved] = useState(() => draftOf(post, DEFAULT_AUTHOR))
  const [draft, setDraft] = useState(saved)
  const leaving = useRef(false)
  const dirty = JSON.stringify(draft) !== JSON.stringify(saved)
  const english = draft.texts.en ?? blank
  usePageTitle(post ? english.title || m.content_post_edit() : m.content_post_new())

  const set = (changes: Partial<Draft>) => setDraft((current) => ({ ...current, ...changes }))
  const setText = (code: TextLanguage, changes: Partial<PostText>) =>
    setDraft((current) => ({ ...current, texts: { ...current.texts, [code]: { ...blank, ...current.texts[code], ...changes } } }))

  const { busy, error, submit } = useSubmit(async () => {
    const scheduled = draft.status === 'scheduled'
    const input: PostInput = {
      slug: draft.slug.trim(),
      texts: writtenTexts(draft.texts),
      category: draft.category,
      tags: parseTags(draft.tags),
      cover: draft.cover,
      author: draft.author.trim(),
      published: draft.status !== 'draft',
      // A scheduled post takes the chosen time; a published one keeps its first date, or
      // the server dates it now.
      publishAt: scheduled ? fromLocalInput(draft.publishAt) : null,
    }
    if (post && draft.status === 'published') {
      // The server's own dates, since an earlier save here may have published it.
      const stored = await contentApi.post(post.pid)
      if (stored.status === 'published') input.publishAt = stored.publishAt ?? null
    }
    const answer = await contentApi.savePost(post?.pid, input)
    announce(answer.site)
    // Only what was sent: anything typed meanwhile stays unsaved.
    setSaved(draft)
    if (!post && 'pid' in answer) {
      leaving.current = true
      void navigate(`/content/posts/${answer.pid}`, { replace: true })
    }
  })

  const statuses = (['draft', 'published', 'scheduled'] as const).map((value) => ({ value, label: statusLabel[value]() }))
  const categoryItems = [{ value: '', label: m.content_no_category() }, ...categories.map((item) => ({ value: item.pid, label: item.texts.en?.name ?? item.slug }))]
  const submitLabel = draft.status === 'draft' ? m.content_save_draft() : draft.status === 'scheduled' ? m.content_schedule() : post && saved.status === 'published' ? m.content_update() : m.content_publish()

  return (
    <Form className="flex w-full flex-col gap-6" onSubmit={submit}>
      <UnsavedGuard dirty={dirty} bypass={leaving} />
      <div className="flex flex-col gap-3">
        <Link to="/content" className="inline-flex items-center gap-1 text-muted-foreground text-sm hover:text-foreground">
          <Icon icon={ArrowLeft01Icon} className="rtl:-scale-x-100" />
          {m.content_posts()}
        </Link>
        <PageHeader title={post ? english.title || m.content_post_edit() : m.content_post_new()} description={post ? undefined : m.content_post_new_description()}>
          {post && <PostStatusBadge status={saved.status} />}
          <Button type="submit" loading={busy} disabled={!!post && !dirty}>
            {submitLabel}
          </Button>
        </PageHeader>
      </div>
      <AuthError error={error} />
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <Card>
          <CardPanel className="flex flex-col gap-5">
            <LanguageTabs filled={(code) => filledIn(draft.texts[code])}>
              {(code, needed) => {
                const text = draft.texts[code] ?? blank
                return (
                  <>
                    <TextField name={`title-${code}`} label={m.content_post_title()} lang={code} dir="auto" required={needed} maxLength={150} value={text.title} onValueChange={(title) => setText(code, { title })} />
                    <Field name={`excerpt-${code}`}>
                      <FieldLabel>{m.content_post_excerpt()}</FieldLabel>
                      <Textarea lang={code} dir="auto" maxLength={300} value={text.excerpt} onChange={(event) => setText(code, { excerpt: event.target.value })} />
                      <FieldDescription>{m.content_post_excerpt_hint()}</FieldDescription>
                    </Field>
                    <RichTextEditor label={m.content_post_body()} required={needed} maxLength={100_000} value={text.body} onValueChange={(body) => setText(code, { body })} />
                    <BlockHelp />
                    <details className="rounded-lg border p-4">
                      <summary className="cursor-pointer font-medium text-sm">{m.content_seo()}</summary>
                      <div className="mt-4 flex flex-col gap-4">
                        <TextField name={`seo-title-${code}`} label={m.content_seo_title()} hint={m.content_seo_title_hint()} lang={code} dir="auto" maxLength={70} value={text.seoTitle} onValueChange={(seoTitle) => setText(code, { seoTitle })} />
                        <TextField name={`seo-description-${code}`} label={m.content_seo_description()} hint={m.content_seo_description_hint()} lang={code} dir="auto" maxLength={160} value={text.seoDescription} onValueChange={(seoDescription) => setText(code, { seoDescription })} />
                      </div>
                    </details>
                  </>
                )
              }}
            </LanguageTabs>
          </CardPanel>
        </Card>
        <div className="flex flex-col gap-6 lg:sticky lg:top-20">
          <Card>
            <CardHeader>
              <CardTitle className="text-base">{m.content_publishing()}</CardTitle>
            </CardHeader>
            <CardPanel className="flex flex-col gap-4">
              <SelectField name="status" label={m.content_status()} value={draft.status} items={statuses} onValueChange={(status) => set({ status })} />
              {draft.status === 'scheduled' && (
                <Field name="publishAt">
                  <FieldLabel>{m.content_publish_at()}</FieldLabel>
                  <Input type="datetime-local" required value={draft.publishAt} onChange={(event) => set({ publishAt: event.target.value })} />
                  <FieldError match="valueMissing">{m.field_required()}</FieldError>
                  <FieldDescription>{m.content_publish_at_hint()}</FieldDescription>
                </Field>
              )}
              <TextField name="slug" label={m.content_slug()} hint={m.content_slug_hint()} dir="ltr" maxLength={80} pattern="[a-z0-9]+(-[a-z0-9]+)*" value={draft.slug} onValueChange={(slug) => set({ slug: slug.toLowerCase() })} />
            </CardPanel>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle className="text-base">{m.content_details()}</CardTitle>
            </CardHeader>
            <CardPanel className="flex flex-col gap-4">
              <SelectField name="category" label={m.content_category()} value={draft.category ?? ''} items={categoryItems} onValueChange={(category) => set({ category: category || null })} />
              <TextField name="tags" label={m.content_tags()} hint={m.content_tags_hint()} dir="auto" maxLength={450} value={draft.tags} onValueChange={(tags) => set({ tags })} />
              <TextField name="author" label={m.content_author()} dir="auto" required maxLength={100} value={draft.author} onValueChange={(author) => set({ author })} />
              <ImageField label={m.content_cover()} hint={m.content_cover_hint()} value={draft.cover} onValueChange={(cover) => set({ cover })} />
            </CardPanel>
          </Card>
        </div>
      </div>
    </Form>
  )
}
