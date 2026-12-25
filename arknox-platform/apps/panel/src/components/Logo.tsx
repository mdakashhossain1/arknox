import { SeasonLogo } from '@/season/SeasonLogo'

/** `plain` is for pictures of the product, which never wear a look. */
export function Logo({ className, plain }: { className?: string; plain?: boolean }) {
  if (plain) return <img src="/logo-orange.svg" alt="" className={className} />
  return <SeasonLogo className={className} />
}
