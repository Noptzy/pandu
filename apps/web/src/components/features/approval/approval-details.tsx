import type { Approval } from "@web/libs/api"
import type { ReactElement } from "react"
import { APPROVAL_COPY } from "./approval-copy.ts"

export function ApprovalDetails(props: { details: Approval["details"] }): ReactElement {
	return (
		<dl aria-label={APPROVAL_COPY.details} className="m-0 mt-2.5 grid max-h-60 overflow-auto">
			{props.details.map((detail) => (
				<div
					key={`${detail.label}|${detail.value}`}
					className="flex justify-between gap-4 py-2.5 text-[14px] [&+div]:border-t [&+div]:border-accent-line"
				>
					<dt className="text-text-muted">{detail.label}</dt>
					<dd className="m-0 min-w-0 text-right font-semibold">{detail.value}</dd>
				</div>
			))}
		</dl>
	)
}
