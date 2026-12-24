import { PermissionResult } from "@web/components/features/approval"
import { Button, ButtonLink, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import { SUMMARY_COPY } from "../_constants/summary-copy.ts"
import { DESTINATIONS } from "../_data/destinations.ts"

type PlanFooterProps = {
	note: string
	day: string
	isUsed: boolean
	isSending: boolean
	onUse: () => void
}

export function PlanFooter(props: PlanFooterProps): ReactElement {
	return (
		<div className="mt-auto flex items-center justify-between gap-4 border-t border-border px-6 pt-3.5 pb-5 max-[640px]:flex-col max-[640px]:items-stretch max-[640px]:px-4">
			{props.isUsed && (
				<PermissionResult isDone lead={`Rencana ${props.day}`} rest={` ${SUMMARY_COPY.planUsed}`} />
			)}
			{!props.isUsed && (
				<p className="min-w-0 text-[13px] text-text-muted [overflow-wrap:anywhere]">{props.note}</p>
			)}
			<div className="flex flex-none gap-2 max-[640px]:*:flex-1">
				<ButtonLink {...DESTINATIONS.produksi}>{SUMMARY_COPY.seeMath}</ButtonLink>
				{!props.isUsed && (
					<Button variant="primary" isPending={props.isSending} onPress={props.onUse}>
						{SUMMARY_COPY.usePlan}
						{props.isSending && <Spinner />}
					</Button>
				)}
			</div>
		</div>
	)
}
