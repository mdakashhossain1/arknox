import { ArrowRight01Icon, CornerDownRightIcon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import type { IconSvgElement } from "@hugeicons/react";
import { cn } from "@/lib/utils";


interface Item {
  title: string;
  summary: string;
  href: string;
  image: string;
  icons: [IconSvgElement, IconSvgElement, IconSvgElement];
}

interface ServicesScrollProps {
  heading: string;
  description: string;
  cta: { text: string; url: string };
  linkText: string;
  buttonLabel: string;
  tags: [string, string, string];
  items: Item[];
  className?: string;
}

const handlePos = ["-top-1 -left-1", "-top-1 -right-1", "-bottom-1 -left-1", "-right-1 -bottom-1"];

const Handles = ({ outline }: { outline: string }) => (
  <>
    {handlePos.map((pos) => (
      <span key={pos} className={cn("absolute size-2 rounded-[2px] border-[1.5px] bg-white", outline, pos)} />
    ))}
  </>
);

const Cursor = ({ className, cursor, tag, label }: { className: string; cursor: string; tag: string; label: string }) => (
  <div aria-hidden="true" className={cn("pointer-events-none absolute z-30 flex items-start", className)}>
    <svg viewBox="0 0 20 22" className={cn("size-5 drop-shadow-sm", cursor)}>
      <path d="M2 1.5 18 9.6l-7.2 1.8L7.6 19.5Z" fill="currentColor" stroke="white" strokeWidth="1.5" strokeLinejoin="round" />
    </svg>
    <span className={cn("mt-4 -ms-1 rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap", tag)}>{label}</span>
  </div>
);

const logoOutline = ["svc-logo-0", "svc-logo-1", "svc-logo-2"];
const logoLeft = ["left-[8%]", "left-[36%]", "left-[64%]"];

const ServicesScroll = ({ heading, description, cta, linkText, buttonLabel, tags, items, className }: ServicesScrollProps) => {
  return (
    <section data-services-scroll data-step="0" className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-2 lg:gap-20">
          <div className="top-28 h-fit space-y-7 py-8 lg:sticky">
            <h2 className="relative w-fit text-4xl font-semibold tracking-tight text-balance lg:text-6xl">{heading}</h2>
            <p className="text-base text-foreground/60">{description}</p>
            <div dir="ltr" className="svc-canvas relative aspect-square w-full overflow-hidden rounded-2xl border border-border bg-surface bg-[radial-gradient(var(--color-border)_1px,transparent_1px)] [background-size:16px_16px]">
              {items.map((item, index) => (
                <p key={item.title} data-svc-s={index} className="absolute start-[4%] top-[3%] text-[10px] font-medium text-muted-foreground md:text-xs">{item.title}</p>
              ))}
              <div className="absolute start-[4%] top-[9%] h-[87%] w-[92%] rounded-md border border-border bg-background" />
              <div className="absolute left-[56%] top-[18%] h-[5%] w-[34%] rounded-full bg-foreground/80" />
              <div className="absolute left-[56%] top-[26%] h-[5%] w-[24%] rounded-full bg-foreground/80" />
              <div className="absolute left-[56%] top-[36%] h-[2.5%] w-[36%] rounded-full bg-muted-foreground/30" />
              <div className="absolute left-[56%] top-[41%] h-[2.5%] w-[30%] rounded-full bg-muted-foreground/30" />

              {logoOutline.map((cls, i) => (
                <div key={cls} className={cn("absolute top-[76%] h-[9%] w-[24%]", logoLeft[i])}>
                  <div className="relative size-full rounded-md bg-surface">
                    {items.map((item, index) => (
                      <span key={item.title} data-svc-s={index} className="absolute inset-0 items-center justify-center text-primary">
                        <HugeiconsIcon icon={item.icons[i]} className="size-[45%]" />
                      </span>
                    ))}
                  </div>
                  <span className={cn("absolute -inset-0.5 rounded-md border-[1.5px] border-amber-500 opacity-0", cls)} />
                </div>
              ))}

              <div className="svc-img absolute overflow-hidden rounded-sm">
                {items.map((item, index) => (
                  <div key={item.title} className={cn("svc-layer absolute inset-0", `svc-layer-${index}`)}>
                    <img src={item.image} alt="" width={480} height={320} loading="lazy" decoding="async" className="size-full object-cover" />
                  </div>
                ))}
              </div>
              <div className="svc-sel-img pointer-events-none absolute z-10 opacity-0">
                <div className="absolute inset-0 border-[1.5px] border-violet-500" />
                <Handles outline="border-violet-500" />
              </div>

              <div aria-hidden="true" className="svc-guide absolute top-[13%] left-[56%] z-10 h-[57%] w-px bg-rose-500 opacity-0" />
              <div aria-hidden="true" className="svc-guide absolute top-[43.5%] left-[69%] z-10 flex h-[7.5%] w-px items-center bg-rose-500 opacity-0">
                <span className="ms-1.5 rounded bg-rose-500 px-1 text-[10px] leading-4 font-medium text-white tabular-nums">24</span>
              </div>

              <div className="svc-btn absolute flex items-center justify-center rounded-md bg-primary text-[10px] font-medium text-white md:text-xs">
                {buttonLabel}
              </div>
              <div className="svc-sel-btn pointer-events-none absolute z-10 opacity-0">
                <div className="svc-btn absolute -inset-1">
                  <div className="absolute inset-0 rounded-sm border-[1.5px] border-sky-600" />
                  <Handles outline="border-sky-600" />
                </div>
              </div>

              <div aria-hidden="true" className="svc-marquee absolute z-10 border border-amber-500 bg-amber-500/10 opacity-0" />
              <div aria-hidden="true" className="svc-group pointer-events-none absolute top-[74.5%] left-[7.2%] z-10 h-[12%] w-[85.6%] opacity-0">
                <div className="absolute inset-0 border-[1.5px] border-amber-500" />
                <Handles outline="border-amber-500" />
              </div>

              <Cursor className="svc-cur-a" cursor="text-violet-500" tag="bg-violet-500 text-white" label={tags[0]} />
              <Cursor className="svc-cur-b" cursor="text-sky-600" tag="bg-sky-600 text-white" label={tags[1]} />
              <Cursor className="svc-cur-c" cursor="text-amber-500" tag="bg-amber-500 text-white" label={tags[2]} />
            </div>
            <a href={cta.url} className="inline-flex h-10 items-center gap-2 rounded-md px-4 text-sm font-medium transition-colors hover:bg-surface">
              <HugeiconsIcon icon={CornerDownRightIcon} className="size-4 text-primary rtl:-scale-x-100" />
              {cta.text}
            </a>
          </div>
          <ul className="w-full lg:ps-16">
            {items.map((item, index) => (
              <li key={item.title} data-service-step={index} className="relative flex flex-col justify-between gap-10 border-b border-border py-8 last:border-b-0 lg:py-16">
                <div className="flex w-fit items-center justify-center px-4 py-1 text-7xl tracking-tighter text-primary/80 lg:text-9xl">0{index + 1}</div>
                <div>
                  <h3 className="mb-4 text-2xl font-semibold tracking-tighter lg:text-3xl">{item.title}</h3>
                  <p className="text-foreground/60">{item.summary}</p>
                  <a href={item.href} className="group mt-5 inline-flex items-center gap-1.5 text-sm font-medium text-primary hover:underline">
                    {linkText}
                    <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" />
                  </a>
                </div>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </section>
  );
};

export { ServicesScroll };
