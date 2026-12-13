import { lazy, Suspense } from 'react'
import { Skeleton } from '@/components/ui/skeleton'
import type { RichTextEditorProps } from './RichTextEditorImpl'

const Editor = lazy(() => import('./RichTextEditorImpl'))

export function RichTextEditor(props: RichTextEditorProps) {
  return (
    <Suspense fallback={<Skeleton className="h-52 w-full rounded-lg" />}>
      <Editor {...props} />
    </Suspense>
  )
}
