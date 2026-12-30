import { PermissionResult } from "@web/components/features/approval"
import { LIME_CTA, PILL } from "@web/components/layout"
import { Button, ButtonLink, Spinner } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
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
		<div className="mt-auto flex items-center justify-between gap-4 border-t border-border px-7 pt-4 pb-6 max-[640px]:flex-col max-[640px]:items-stretch max-[640px]:px-4">
			{props.isUsed && (
				<PermissionResult isDone lead={`Rencana ${props.day}`} rest={` ${SUMMARY_COPY.planUsed}`} />
			)}
			{!props.isUsed && (
				<p className="min-w-0 text-[13px] text-text-muted [overflow-wrap:anywhere]">{props.note}</p>
			)}
			<div className="flex flex-none gap-2 max-[640px]:*:flex-1">
				<ButtonLink className={PILL} {...DESTINATIONS.produksi}>
					{SUMMARY_COPY.seeMath}
				</ButtonLink>
				{!props.isUsed && (
					<Button
						variant="primary"
						className={cn(PILL, LIME_CTA)}
						isPending={props.isSending}
						onPress={props.onUse}
					>
						{SUMMARY_COPY.usePlan}
						{props.isSending && <Spinner />}
					</Button>
				)}
			</div>
		</div>
	)
}
