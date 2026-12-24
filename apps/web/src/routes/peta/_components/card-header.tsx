import { FOCUS_TARGET } from "@web/components/features/area"
import { IconButton } from "@web/components/ui"
import type { ReactElement } from "react"

type CardHeaderProps = {
	title: string
	subtitle: string
	closeLabel: string
	onClose: () => void
}

export function CardHeader(props: CardHeaderProps): ReactElement {
	return (
		<div className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3 gap-y-0.5 pt-[18px] pr-4 pl-5">
			<h2
				tabIndex={-1}
				aria-live="polite"
				data-focus-target={FOCUS_TARGET.card}
				className="text-[22px] leading-7 [overflow-wrap:anywhere]"
			>
				{props.title}
			</h2>
			<p className="col-start-1 text-[13px] text-text-muted [overflow-wrap:anywhere]">
				{props.subtitle}
			</p>
			<IconButton
				icon="x"
				aria-label={props.closeLabel}
				onPress={props.onClose}
				className="col-start-2 row-span-2 row-start-1 -mt-1"
			/>
		</div>
	)
}
