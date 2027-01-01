import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface PromoBanner2Props {
  message: string;
  discount?: string;
  link?: string;
  linkText?: string;
  className?: string;
}

const PromoBanner2 = ({ message, discount, link, linkText, className }: PromoBanner2Props) => {
  return (
    <div className={cn("w-full bg-primary text-white", className)}>
      <div className="wrap py-2.5">
        <div className="flex flex-wrap items-center justify-center gap-x-4 gap-y-1 text-center text-sm">
          <span className="font-semibold">{message}</span>
          {discount && (
            <>
              <span className="hidden sm:inline">·</span>
              <span>{discount}</span>
            </>
          )}
          {link && linkText && (
            <a href={link} className="inline-flex items-center gap-1 font-medium underline underline-offset-4 hover:no-underline">
              {linkText}
              <HugeiconsIcon icon={ArrowRight01Icon} className="size-3 rtl:-scale-x-100" />
            </a>
          )}
        </div>
      </div>
    </div>
  );
};

export { PromoBanner2 };
