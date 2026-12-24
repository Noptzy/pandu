import type { ErrorComponentProps } from "@tanstack/react-router"
import { Button, Card } from "@web/components/ui"
import { usePetaError } from "@web/routes/peta/_hooks/use-peta-error.ts"
import type { ReactElement } from "react"
import { PAGE_COPY } from "../_constants/dashboard-copy.ts"

export function DashboardError(props: ErrorComponentProps): ReactElement {
	const view = usePetaError(props)

	return (
		<Card className="m-8 grid justify-items-start gap-4 p-6">
			<div className="grid gap-1">
				<h2 className="text-[20px] leading-7">{view.title}</h2>
				<p role="alert" className="text-[14px] text-text-muted">
					{view.message}
				</p>
				{view.supportCode && (
					<small className="text-[12px] text-text-faint [overflow-wrap:anywhere]">
						{view.supportCode}
					</small>
				)}
			</div>
			<Button variant="primary" icon="refresh" onPress={view.retry}>
				{PAGE_COPY.retry}
			</Button>
		</Card>
	)
}
