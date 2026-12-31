import type { SVGProps } from "react";
import { AsteriskIcon, CornerDownRightIcon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";
interface Process1Step {
  title: string;
  description: string;
}

interface Process1Props {
  heading: string;
  description: string;
  buttonText: string;
  buttonUrl: string;
  steps: Process1Step[];
  className?: string;
}

const Process1 = ({
  heading,
  description,
  buttonText,
  buttonUrl,
  steps,
  className,
}: Process1Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-6 lg:gap-20">
          <div className="top-10 col-span-2 h-fit w-fit gap-3 space-y-7 py-8 lg:sticky">
            <div className="relative w-fit text-4xl font-semibold tracking-tight lg:text-6xl">
              {" "}
              <h2 className="w-fit">{heading}</h2>
              <HugeiconsIcon icon={AsteriskIcon} className="absolute -top-2 -end-2 size-5 text-accent md:size-10 lg:-end-14" />
            </div>
            <p className="text-base text-muted-foreground">{description}</p>

            <Button
              asChild
              variant="ghost"
              className="flex items-center justify-start gap-2"
            >
              <a href={buttonUrl}>
                <HugeiconsIcon icon={CornerDownRightIcon} className="text-accent" />
                {buttonText}
              </a>
            </Button>
          </div>
          <ul className="relative col-span-4 w-full lg:ps-22">
            {steps.map((step, index) => (
              <li
                key={index}
                className="relative flex flex-col gap-6 border-t py-8 md:flex-row md:gap-16 lg:py-10"
              >
                <Illustration className="absolute top-4 end-0 text-primary" />

                <div className="flex size-12 items-center justify-center bg-surface px-4 py-1 tracking-tighter">
                  0{index + 1}
                </div>
                <div className="">
                  <h3 className="mb-4 text-2xl font-semibold tracking-tighter lg:text-3xl">
                    {step.title}
                  </h3>
                  <p className="text-muted-foreground">{step.description}</p>
                </div>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </section>
  );
};

export { Process1 };

const Illustration = (props: SVGProps<SVGSVGElement>) => {
  return (
    <svg
      width="22"
      height="20"
      viewBox="0 0 22 20"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      {...props}
    >
      <line
        x1="0.607422"
        y1="2.57422"
        x2="21.5762"
        y2="2.57422"
        stroke="currentColor"
        strokeWidth="4"
      />
      <line
        x1="19.5762"
        y1="19.624"
        x2="19.5762"
        y2="4.57422"
        stroke="currentColor"
        strokeWidth="4"
      />
    </svg>
  );
};
