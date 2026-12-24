import { Button, IconButton, LetterMark } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { useCompareBar } from "../_hooks/use-compare-bar.ts"

const FRAME = [
	"absolute top-4 left-[170px] z-[6] flex max-w-[calc(100%-186px)] items-center gap-2 rounded-[14px] border border-border-strong bg-surface py-1.5 pr-1.5 pl-3 whitespace-nowrap shadow-md",
	"min-[901px]:has-[~[data-panel=detail]]:max-w-[calc(100%-586px)] min-[901px]:has-[~[data-panel=detail]]:flex-wrap",
	"[transition:opacity_180ms_var(--ease-out),scale_180ms_var(--ease-out)] starting:scale-[.97] starting:opacity-0",
	"max-[900px]:top-[112px] max-[900px]:left-[162px] max-[900px]:max-w-[calc(100%-174px)]",
]

export function CompareBar(): ReactElement {
	const view = useCompareBar()

	return (
		<>
			{view.visible && (
				<section
					aria-label={view.label}
					tabIndex={-1}
					data-focus-target={view.focusTarget}
					data-compare-bar=""
					className={cn(FRAME)}
				>
					<ul className="m-0 flex min-w-0 list-none flex-wrap gap-2.5 p-0 text-[13px] max-[900px]:sr-only">
						{view.chips.map((chip) => (
							<li key={chip.id} className="flex min-w-0 items-center gap-1.5">
								<LetterMark letter={chip.letter} />
								<span title={chip.name} className="max-w-32 truncate">
									{chip.name}
								</span>
							</li>
						))}
					</ul>
					{view.canOpen && (
						<Button size="sm" variant="primary" icon="cols" onPress={view.open}>
							{view.openLabel}
						</Button>
					)}
					{view.hint && <span className="text-[13px] text-text-faint">{view.hint}</span>}
					<IconButton icon="x" aria-label={view.clearLabel} onPress={view.clear} />
				</section>
			)}
		</>
	)
}
