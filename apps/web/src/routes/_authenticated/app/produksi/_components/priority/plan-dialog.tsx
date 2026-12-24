import { Button, Dialog, Icon, ReviewList, Spinner } from "@web/components/ui"
import type { PlanDialogModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-plan-dialog.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"

export function PlanDialog(props: { plan: PlanDialogModel }): ReactElement {
	const { plan } = props
	return (
		<Dialog
			isOpen={plan.isOpen}
			onOpenChange={plan.setOpen}
			title="Pakai rencana ini untuk besok?"
			description={plan.view?.summary}
			closeIcon={<Icon name="x" />}
		>
			{plan.view && <ReviewList rows={plan.view.rows} />}
			{plan.view?.risks.map((risk) => (
				<p key={risk} className="text-text-muted [overflow-wrap:anywhere]">
					{risk}
				</p>
			))}
			<DialogActions>
				<Button isDisabled={plan.isSending} onPress={() => plan.setOpen(false)}>
					Batal
				</Button>
				<Button variant="primary" isPending={plan.isSending} onPress={plan.take}>
					Pakai rencana
					{plan.isSending && <Spinner />}
				</Button>
			</DialogActions>
		</Dialog>
	)
}
