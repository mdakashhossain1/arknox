import { Logo } from '@/components/Logo'
import { lazy, Suspense, type ReactNode } from 'react'
import { LanguageSelect } from '../LanguageSelect'
import { ThemeSelect } from '../ThemeSelect'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { SeasonLook } from '../season/SeasonLook'
import { SeasonSwitch } from '../season/SeasonSwitch'
import { useMediaQuery } from '../useMediaQuery'

const ProductPreview = lazy(() => import('../preview/ProductPreview'))

export function AuthShell({ children }: { children: ReactNode }) {
  const wide = useMediaQuery('(min-width: 64rem)')
  const links = [
    { page: 'privacy', label: m.footer_privacy() },
    { page: 'terms', label: m.footer_terms() },
    { page: 'contact', label: m.footer_help() },
  ] as const

  return (
    <div className="isolate grid min-h-svh bg-window lg:grid-cols-[minmax(28rem,2fr)_3fr]">
      <SeasonLook />
      <div className="flex min-w-0 flex-col gap-6 px-6 py-7 sm:px-10 lg:gap-10">
        <header className="mx-auto w-full max-w-md lg:max-w-105">
          <p className="flex w-fit items-center gap-2 text-2xl font-bold tracking-tight" dir="ltr">
            <Logo className="size-9" />
            Arknox
          </p>
        </header>
        <main className="mx-auto flex w-full max-w-md flex-1 flex-col justify-start sm:justify-center lg:max-w-105">{children}</main>
        <footer className="flex flex-wrap items-center justify-center gap-x-2 text-sm text-muted-foreground lg:mx-auto lg:w-full lg:max-w-105 lg:justify-start">
          {links.map(({ page, label }) => (
            <span key={page} className="contents">
              <a href={siteLink(page)} target="_blank" rel="noopener" className="rounded-sm py-1 hover:text-foreground">
                {label}
              </a>
              <span aria-hidden="true">·</span>
            </span>
          ))}
          <LanguageSelect />
          <span aria-hidden="true">·</span>
          <ThemeSelect />
          <SeasonSwitch />
        </footer>
      </div>
      {wide && (
        <aside
          aria-label={m.preview_label()}
          className="sticky top-0 flex h-svh min-w-0 flex-col gap-8 overflow-hidden border-s bg-stage ps-10 pt-12 xl:gap-10 xl:ps-18 xl:pt-20"
        >
          <p className="max-w-lg pe-10 text-4xl leading-[1.1] font-extrabold tracking-tight text-balance xl:text-[3.25rem]">
            {m.preview_headline()}
          </p>
          <Suspense fallback={null}>
            <ProductPreview />
          </Suspense>
        </aside>
      )}
    </div>
  )
}
