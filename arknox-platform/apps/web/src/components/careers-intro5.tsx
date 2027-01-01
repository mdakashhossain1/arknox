import { Fragment } from "react";
import { cn } from "@/lib/utils";

interface HeadingPart {
  text: string;
  label?: "amber" | "primary";
}

interface CollagePhoto {
  src: string;
  alt: string;
}

interface CareersIntro5Props {
  heading: HeadingPart[];
  photos: CollagePhoto[];
  className?: string;
}

const SLOTS = [
  {
    className: "aspect-square md:absolute md:top-[20%] md:start-0 md:aspect-4/3 md:w-[25%]",
    motion: "[--r:-5deg] [--fx:70%]",
  },
  {
    className: "aspect-square md:absolute md:top-[4%] md:start-[21%] md:z-10 md:aspect-3/4 md:w-[19%]",
    motion: "[--r:3.5deg] [--fx:-70%]",
  },
  {
    className: "z-10 col-span-2 aspect-video md:absolute md:top-[17%] md:start-[36.5%] md:z-20 md:aspect-4/3 md:w-[27%]",
    motion: "[--r:-2deg] [--fx:0%]",
  },
  {
    className: "aspect-square md:absolute md:top-[4%] md:end-[21%] md:z-10 md:aspect-3/4 md:w-[19%]",
    motion: "[--r:5deg] [--fx:70%]",
  },
  {
    className: "aspect-square md:absolute md:top-[20%] md:end-0 md:aspect-4/3 md:w-[25%]",
    motion: "[--r:-3deg] [--fx:-70%]",
  },
];

const PHOTO_DELAYS = ["delay-[0.39s]", "delay-[0.27s]", "delay-[0.15s]", "delay-[0.27s]", "delay-[0.39s]"];

const CareersIntro5 = ({ heading, photos, className }: CareersIntro5Props) => {
  const items = photos.slice(0, SLOTS.length);

  return (
    <section data-collage-intro className={cn("overflow-x-clip pt-16 pb-8 md:pt-24 md:pb-12", className)}>
      <div className="wrap">
        <div className="flex flex-col items-center gap-16 md:gap-20">
          <h2 className="max-w-6xl text-center text-5xl leading-[1.18] font-semibold tracking-tighter text-balance md:text-7xl lg:text-8xl">
            {heading.map((part, index) =>
              part.label ? (
                <Fragment key={index}>
                  <span
                    data-intro-anim
                    className={cn(
                      "intro-label inline-block rounded-[0.14em] px-[0.16em] pb-[0.14em] leading-none whitespace-nowrap",
                      part.label === "amber" ? "bg-[#ffc53d] text-black [--r:-4deg]" : "bg-primary text-white [--r:2deg]",
                    )}
                  >
                    {part.text}
                  </span>{" "}
                </Fragment>
              ) : (
                <span key={index}>{part.text} </span>
              ),
            )}
          </h2>
          <div className="grid w-full grid-cols-2 gap-3 md:relative md:block md:aspect-[3.4/1]">
            {items.map((photo, index) => (
              <div
                key={photo.src}
                data-intro-anim
                className={cn(
                  "intro-photo overflow-hidden rounded-xl bg-surface ring-4 ring-background md:rounded-2xl md:ring-6",
                  SLOTS[index].className,
                  SLOTS[index].motion,
                  PHOTO_DELAYS[index],
                )}
              >
                <img src={photo.src} alt={photo.alt} width={900} height={675} loading="lazy" className="size-full object-cover" />
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { CareersIntro5 };
