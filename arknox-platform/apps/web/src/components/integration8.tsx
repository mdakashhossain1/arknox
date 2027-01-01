import { cn } from "@/lib/utils";

interface Logo {
  name: string;
  body: string;
  color: string;
}

interface Integration8Props {
  heading: string;
  description: string;
  logos: Logo[];
  className?: string;
}

const isDark = (hex: string) => {
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 40;
};

const Pill = ({ logo }: { logo: Logo }) => (
  <div className="flex shrink-0 items-center justify-center gap-4 rounded-full bg-surface px-5 py-2">
    <svg viewBox="0 0 24 24" fill={isDark(logo.color) ? "currentColor" : `#${logo.color}`} aria-hidden="true" className="size-5" dangerouslySetInnerHTML={{ __html: logo.body }} />
    <p className="text-lg">{logo.name}</p>
  </div>
);

const Row = ({ logos, reverse }: { logos: Logo[]; reverse?: boolean }) => (
  <div className={cn("mq group flex overflow-hidden py-2", reverse && "mq-reverse")}>
    {[false, true].map((copy) => (
      <div key={String(copy)} aria-hidden={copy ? "true" : undefined} className="mq-track flex shrink-0 items-center gap-4 pe-4">
        {logos.map((logo) => (
          <Pill key={logo.name} logo={logo} />
        ))}
      </div>
    ))}
  </div>
);

const Integration8 = ({ heading, description, logos, className }: Integration8Props) => {
  const reversed = [...logos].reverse();
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <h2 className="text-center text-5xl font-medium tracking-tight text-balance md:text-7xl">{heading}</h2>
        <p className="mx-auto mt-4 max-w-xl text-center tracking-tight text-muted-foreground/80 md:text-lg">{description}</p>

        <div dir="ltr" className="relative mt-12">
          <Row logos={logos} />
          <Row logos={logos} reverse />
          <Row logos={reversed} />
          <Row logos={reversed} reverse />
          <div className="pointer-events-none absolute inset-y-0 start-0 w-36 bg-gradient-to-r from-background" />
          <div className="pointer-events-none absolute inset-y-0 end-0 w-36 bg-gradient-to-l from-background" />
        </div>
      </div>
    </section>
  );
};

export { Integration8 };
