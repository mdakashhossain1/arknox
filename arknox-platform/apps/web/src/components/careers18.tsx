import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Role {
  title: string;
  summary: string;
  location?: string;
  type: string;
  href: string;
}

interface Group {
  team: string;
  roles: Role[];
}

interface Careers18Props {
  heading: string;
  allLabel: string;
  filterLabel: string;
  groups: Group[];
  className?: string;
}

const Careers18 = ({ heading, allLabel, filterLabel, groups, className }: Careers18Props) => {
  const tabs = [allLabel, ...groups.map((group) => group.team)];

  return (
    <section id="roles" data-role-list className={cn(className)}>
      <div className="relative mx-auto w-[calc(100%-2rem)] max-w-[75rem] pb-20 md:pb-28">
        <div className="px-6 pt-20 pb-12 md:px-10 md:pt-28">
          <div className="flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
            <div className="max-w-2xl">
              <h2 className="text-[2rem] leading-[1.1] font-normal tracking-[-0.035em] text-balance md:text-[2.5rem]">{heading}</h2>
            </div>
            <div role="radiogroup" aria-label={filterLabel} className="flex flex-wrap gap-1.5">
              {tabs.map((team, index) => (
                <label
                  key={team}
                  className="cursor-pointer rounded-full border border-border bg-surface px-3.5 py-1.5 text-sm transition-colors hover:border-foreground/30 has-checked:border-primary has-checked:bg-primary has-checked:text-white has-focus-visible:outline-2 has-focus-visible:outline-primary"
                >
                  <input type="radio" name="role-filter" value={index} defaultChecked={index === 0} className="sr-only" />
                  {team}
                </label>
              ))}
            </div>
          </div>
        </div>
        {groups.map((group, index) => (
          <div key={group.team} data-role-group={index + 1} className="grid lg:grid-cols-[16rem_1fr]">
            <h3 className="px-6 pt-8 pb-4 text-sm text-muted-foreground md:px-10 lg:py-5">
              {group.team} <span className="text-foreground/40">· {group.roles.length}</span>
            </h3>
            <ul className="border-t border-border">
              {group.roles.map((role) => (
                <li key={role.title} className="border-b border-border last:border-b-0">
                  <a href={role.href} className="group flex flex-col gap-2 px-6 py-5 transition-colors hover:bg-surface sm:flex-row sm:items-center sm:gap-6 md:px-10">
                    <span className="flex-1">
                      <span className="block font-medium">{role.title}</span>
                      <span className="text-sm text-muted-foreground">{role.summary}</span>
                    </span>
                    {role.location && <span className="text-sm text-muted-foreground sm:w-56">{role.location}</span>}
                    <span className="flex items-center gap-3 text-sm text-muted-foreground">
                      {role.type}
                      <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 text-foreground transition-transform group-hover:translate-x-0.5 rtl:-scale-x-100 rtl:group-hover:-translate-x-0.5" />
                    </span>
                  </a>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </section>
  );
};

export { Careers18 };
