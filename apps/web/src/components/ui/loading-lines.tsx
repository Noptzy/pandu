import type { ReactElement } from "react"

const LINES = ["satu", "dua", "tiga", "empat", "lima"]

export function LoadingLines(props: { label: string }): ReactElement {
	return (
		<div role="status" className="grid">
			<span className="sr-only">{props.label}</span>
			{LINES.map((line) => (
				<div
					key={line}
					aria-hidden="true"
					className="flex h-[60px] items-center justify-between gap-6 border-b border-border px-5 last:border-b-0"
				>
					<span className="h-3 w-44 max-w-1/2 rounded-[4px] bg-surface-3" />
					<span className="h-3 w-20 rounded-[4px] bg-surface-3 max-[640px]:hidden" />
					<span className="h-3 w-24 rounded-[4px] bg-surface-3 max-[640px]:hidden" />
					<span className="h-3 w-14 rounded-[4px] bg-surface-3" />
				</div>
			))}
		</div>
	)
}
