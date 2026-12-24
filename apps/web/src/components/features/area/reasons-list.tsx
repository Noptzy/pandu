import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import type { NoteItem } from "./card-notes.ts"
import { CardSection } from "./card-section.tsx"

type Tone = "reason" | "risk"

type ReasonsListProps = {
	title: string
	items: readonly NoteItem[]
	tone: Tone
}

const MARKER: Record<Tone, string> = {
	reason: "marker:text-accent",
	risk: "marker:text-warn",
}

export function ReasonsList(props: ReasonsListProps): ReactElement {
	return (
		<CardSection title={props.title}>
			<ul
				className={cn(
					"m-0 grid list-disc gap-2 pl-[18px] text-[14px] text-text-muted [overflow-wrap:anywhere]",
					MARKER[props.tone],
				)}
			>
				{props.items.map((item) => (
					<li key={item.id}>{item.text}</li>
				))}
			</ul>
		</CardSection>
	)
}
