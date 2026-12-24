import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

export type ReviewRow = {
	readonly label: string
	readonly value: string
	readonly id?: string
}

type ReviewListProps = {
	rows: readonly ReviewRow[]
	tone?: "plain" | "accent"
	className?: string
}

const LINES = { plain: "border-border", accent: "border-accent-line" } as const

export function ReviewList(props: ReviewListProps): ReactElement {
	return (
		<dl className={cn("m-0 grid", props.className)}>
			{props.rows.map((row) => (
				<div
					key={row.id ?? row.label}
					className={cn(
						"flex justify-between gap-4 py-2.5 text-[14px] not-first:border-t",
						LINES[props.tone ?? "plain"],
					)}
				>
					<dt className="min-w-0 text-text-muted [overflow-wrap:anywhere]">{row.label}</dt>
					<dd className="m-0 min-w-0 text-right font-semibold [overflow-wrap:anywhere]">
						{row.value}
					</dd>
				</div>
			))}
		</dl>
	)
}
