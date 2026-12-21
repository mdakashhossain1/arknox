import { initial } from '../format'

type Props = { name: string; url: string | null; className?: string }

/** The person's photo in a circle, or the first letter of their name until there is one. */
export function AvatarImage({ name, url, className = '' }: Props) {
  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center overflow-hidden rounded-full bg-accent font-bold ${className}`}
    >
      {url ? <img src={url} alt="" className="size-full object-cover" /> : initial(name)}
    </span>
  )
}
