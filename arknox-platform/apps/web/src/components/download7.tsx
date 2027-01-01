import { useId } from "react";

import { cn } from "@/lib/utils";

interface Download7Props {
  badge: string;
  heading: string;
  stores: { label: string; name: string; body: string; soon: string }[];
  phones: string[];
  className?: string;
}

const roundedRect = (x: number, y: number, width: number, height: number, radius: number) => {
  const right = x + width;
  const bottom = y + height;
  const [a, b, c, d, e, f, g, h] = [1.5287, 1.0885, 0.8684, 0.6315, 0.3728, 0.1691, 0.0749, 0].map((ratio) => ratio * radius);

  return [
    `M${x + a} ${y}H${right - a}`,
    `C${right - b} ${y} ${right - c} ${y + h} ${right - d} ${y + g}`,
    `C${right - e} ${y + f} ${right - f} ${y + e} ${right - g} ${y + d}`,
    `C${right} ${y + c} ${right} ${y + b} ${right} ${y + a}V${bottom - a}`,
    `C${right} ${bottom - b} ${right} ${bottom - c} ${right - g} ${bottom - d}`,
    `C${right - f} ${bottom - e} ${right - e} ${bottom - f} ${right - d} ${bottom - g}`,
    `C${right - c} ${bottom} ${right - b} ${bottom} ${right - a} ${bottom}H${x + a}`,
    `C${x + b} ${bottom} ${x + c} ${bottom} ${x + d} ${bottom - g}`,
    `C${x + e} ${bottom - f} ${x + f} ${bottom - e} ${x + g} ${bottom - d}`,
    `C${x} ${bottom - c} ${x} ${bottom - b} ${x} ${bottom - a}V${y + a}`,
    `C${x} ${y + b} ${x} ${y + c} ${x + g} ${y + d}`,
    `C${x + f} ${y + e} ${x + e} ${y + f} ${x + d} ${y + g}`,
    `C${x + c} ${y} ${x + b} ${y} ${x + a} ${y}Z`,
  ].join("");
};

const screenPath = roundedRect(17, 15, 402, 874, 62);
const rimPath = roundedRect(2.5, 1.5, 431, 901, 76) + roundedRect(11, 10, 414, 884, 67.5);
const bezelPath = roundedRect(7, 6, 422, 892, 71.5);

const Iphone = ({ src, className }: { src: string; className?: string }) => {
  const id = useId();
  return (
    <div className={cn("relative isolate inline-block aspect-[436/904] w-full align-middle", className)}>
      <div className="absolute top-[1.4381%] left-[3.4404%] h-[97.1239%] w-[93.1193%] overflow-hidden rounded-[14.7783%_/_6.8337%] bg-neutral-900">
        <img src={src} alt="" className="absolute inset-0 block size-full max-w-none object-cover object-top" />
      </div>
      <svg aria-hidden="true" className="pointer-events-none absolute inset-0 block size-full" viewBox="0 0 436 904" fill="none">
        <defs>
          <linearGradient id={`${id}-rim`} x2="0" y2="1">
            <stop stopColor="#c9c5bd" />
            <stop offset=".02" stopColor="#8b8780" />
            <stop offset=".055" stopColor="#efece6" />
            <stop offset=".15" stopColor="#a8a49c" />
            <stop offset=".5" stopColor="#8f8b83" />
            <stop offset=".88" stopColor="#aeaaa2" />
            <stop offset=".95" stopColor="#e6e3dc" />
            <stop offset=".985" stopColor="#7d7972" />
            <stop offset="1" stopColor="#b9b5ad" />
          </linearGradient>
          <linearGradient id={`${id}-key`}>
            <stop stopColor="#d6d2ca" />
            <stop offset=".4" stopColor="#a5a199" />
            <stop offset="1" stopColor="#66635d" />
          </linearGradient>
        </defs>
        <g fill={`url(#${id}-key)`} stroke="#6d6a64" strokeWidth=".6">
          <rect x=".5" y="164" width="5" height="33" rx="1.5" />
          <rect x=".5" y="231" width="5" height="64" rx="1.5" />
          <rect x=".5" y="312" width="5" height="64" rx="1.5" />
          <rect x="430.5" y="262" width="5" height="104" rx="1.5" transform="rotate(180 433 314)" />
        </g>
        <path
          d={rimPath}
          fill={`url(#${id}-rim)`}
          fillRule="evenodd"
          stroke="#77736c"
          strokeWidth=".8"
        />
        <path d="M2.5 92h6M427.5 92h6M2.5 812h6M427.5 812h6" stroke="#6b6861" strokeWidth="4" strokeOpacity=".7" />
        <path
          d={bezelPath + screenPath}
          fill="#050506"
          fillRule="evenodd"
        />
        <path d={bezelPath} stroke="#2c2b29" strokeWidth="1.5" />
        <rect x="189" y="8" width="58" height="2" rx="1" fill="#1c1c1e" />
        <rect x="155" y="29" width="126" height="37" rx="18.5" fill="#000" />
        <circle cx="262" cy="47.5" r="7" fill="#0b0c13" />
        <circle cx="262" cy="47.5" r="4" fill="#121a2e" />
        <circle cx="260.6" cy="46" r="1.4" fill="#41517c" />
      </svg>
    </div>
  );
};

const Download7 = ({ badge, heading, stores, phones, className }: Download7Props) => {
  return (
    <section className={cn("overflow-hidden py-32", className)}>
      <div className="wrap border-b border-border">
        <div className="flex flex-col items-center gap-10">
          <span className="inline-flex items-center rounded-full border border-border px-3 py-1 text-xs font-medium">{badge}</span>
          <h2 className="text-center text-5xl font-bold text-balance md:text-6xl">{heading}</h2>
        </div>
        <div className="mt-16 flex flex-col items-center justify-center gap-6 sm:flex-row">
          {stores.map((store) => (
            <div key={store.name} aria-disabled="true" className="relative flex min-w-56 items-center gap-3 rounded-xl border border-border bg-foreground px-5 py-3 text-background">
              <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-8 shrink-0" dangerouslySetInnerHTML={{ __html: store.body }} />
              <div className="flex flex-col leading-tight">
                <span className="text-[11px] opacity-80">{store.label}</span>
                <span className="text-xl font-semibold">{store.name}</span>
              </div>
              <span className="absolute -top-2.5 end-3 rounded-full bg-primary px-2 py-0.5 text-[10px] font-semibold text-primary-foreground">{store.soon}</span>
            </div>
          ))}
        </div>
        <div className="mt-28 flex items-end justify-center gap-4">
          <div className="order-2 h-[600px] w-full max-w-sm overflow-hidden md:h-[350px] lg:h-[450px] xl:h-[600px]">
            <div className="relative">
              <Iphone src={phones[0]} />
            </div>
          </div>
          <div className="order-1 hidden h-[250px] w-full max-w-sm overflow-hidden md:block lg:h-[350px] xl:h-[450px]">
            <div className="relative">
              <Iphone src={phones[1]} className="size-full" />
            </div>
          </div>
          <div className="order-3 hidden h-[250px] w-full max-w-sm overflow-hidden md:block lg:h-[350px] xl:h-[450px]">
            <div className="relative">
              <Iphone src={phones[2]} className="size-full" />
            </div>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Download7 };
