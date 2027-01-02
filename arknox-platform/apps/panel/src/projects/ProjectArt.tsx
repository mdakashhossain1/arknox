/**
 * Crisp, theme-adaptive minimalist vector spot illustrations matching the approved
 * Projects & Project Detail wireframes. Reads cleanly in both light and dark modes
 * with zero harsh rectangular background box.
 */
export function ProjectsOverviewArt() {
  return (
    <div
      className="relative flex h-40 w-full items-center justify-center overflow-hidden border-b bg-gradient-to-br from-[#f2f5fb] via-[#eef2f9] to-[#e9eef8] dark:from-[#1a1d26] dark:via-[#171a22] dark:to-[#1d1f2a]"
      aria-hidden="true"
    >
      <svg viewBox="0 0 280 140" className="h-32 w-auto" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="84" cy="108" r="14" fill="url(#po-indigo)" opacity="0.9" />
        <rect x="64" y="24" width="148" height="92" rx="14" className="fill-white/85 stroke-slate-200 dark:fill-slate-800/80 dark:stroke-slate-700" strokeWidth="1.5" />
        <path d="M84 62C108 62 118 46 142 46C166 46 176 74 196 74" stroke="url(#po-line)" strokeWidth="2.5" strokeLinecap="round" strokeDasharray="4 4" />
        <rect x="82" y="84" width="46" height="6" rx="3" className="fill-slate-200 dark:fill-slate-600" />
        <rect x="82" y="96" width="84" height="6" rx="3" className="fill-slate-100 dark:fill-slate-700" />
        <circle cx="88" cy="56" r="10" fill="#10B981" />
        <path d="M84 56L87 59L92.5 53" stroke="white" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
        <circle cx="142" cy="46" r="10" fill="#4F46E5" />
        <path d="M138 46L141 49L146.5 43" stroke="white" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
        <circle cx="192" cy="74" r="10" fill="#FF7A3D" />
        <path d="M188.5 74H195.5M192 70.5V77.5" stroke="white" strokeWidth="2" strokeLinecap="round" />
        <path d="M196 42L224 22M224 22H210M224 22V36" stroke="#B84300" strokeWidth="3.5" strokeLinecap="round" strokeLinejoin="round" className="dark:stroke-[#FF7A3D]" />
        <circle cx="222" cy="100" r="4" fill="#FF7A3D" opacity="0.85" />
        <defs>
          <linearGradient id="po-indigo" x1="70" y1="94" x2="98" y2="122" gradientUnits="userSpaceOnUse">
            <stop stopColor="#6366F1" />
            <stop offset="1" stopColor="#4338CA" />
          </linearGradient>
          <linearGradient id="po-line" x1="84" y1="62" x2="196" y2="74" gradientUnits="userSpaceOnUse">
            <stop stopColor="#10B981" />
            <stop offset="0.5" stopColor="#4F46E5" />
            <stop offset="1" stopColor="#FF7A3D" />
          </linearGradient>
        </defs>
      </svg>
    </div>
  )
}

export function ProjectReceiptsArt() {
  return (
    <div
      className="relative flex h-28 w-full items-center justify-center overflow-hidden rounded-xl border bg-gradient-to-br from-[#f2f5fb] via-[#eef2f9] to-[#e9eef8] dark:from-[#1a1d26] dark:via-[#171a22] dark:to-[#1d1f2a]"
      aria-hidden="true"
    >
      <svg viewBox="0 0 240 100" className="h-24 w-auto" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="176" cy="28" r="5" fill="#4F46E5" opacity="0.85" />
        <circle cx="72" cy="68" r="3.5" fill="#FF7A3D" opacity="0.9" />
        <g transform="rotate(-6 112 50)">
          <rect x="86" y="12" width="54" height="72" rx="9" className="fill-white/90 stroke-slate-200 dark:fill-slate-800/85 dark:stroke-slate-700" strokeWidth="1.5" />
          <rect x="97" y="26" width="28" height="5" rx="2.5" className="fill-slate-300 dark:fill-slate-600" />
          <rect x="97" y="38" width="32" height="4" rx="2" className="fill-slate-200 dark:fill-slate-700" />
          <rect x="97" y="48" width="22" height="4" rx="2" className="fill-slate-200 dark:fill-slate-700" />
          <rect x="97" y="64" width="32" height="6" rx="3" className="fill-indigo-100 dark:fill-indigo-900/60" />
        </g>
        <path
          d="M144 42L160 48V62C160 72 153 79 144 83C135 79 128 72 128 62V48L144 42Z"
          className="fill-white stroke-emerald-200 dark:fill-slate-900 dark:stroke-emerald-500/40"
          strokeWidth="1.5"
        />
        <circle cx="144" cy="62" r="10" fill="#10B981" />
        <path d="M139.5 62L142.5 65L148.5 59" stroke="white" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    </div>
  )
}
