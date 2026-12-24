import { Button, Spinner } from "@web/components/ui"
import type { Approval } from "@web/libs/api"
import type { ReactElement, ReactNode } from "react"
import { APPROVAL_COPY } from "./approval-copy.ts"
import { ApprovalDetails } from "./approval-details.tsx"
import { PermissionBox, PermissionResult } from "./permission-box.tsx"
import { useApprovalCard } from "./use-approval-card.ts"

type ApprovalCardProps = {
	approval: Approval
	onDecided?: (approval: Approval) => void
	announces?: boolean
	extra?: ReactNode
	className?: string
}

export function ApprovalCard(props: ApprovalCardProps): ReactElement {
	const view = useApprovalCard(props.approval, {
		onDecided: props.onDecided,
		announces: props.announces,
	})
	return (
		<>
			{view.outcome && <PermissionResult isDone={view.status === "approved"} {...view.outcome} />}
			{!view.outcome && (
				<PermissionBox
					label={APPROVAL_COPY.group}
					className={props.className}
					title={view.title}
					text={view.description}
					details={view.details.length > 0 && <ApprovalDetails details={view.details} />}
				>
					{props.extra}
					<Button
						size="sm"
						isPending={view.isRejecting}
						isDisabled={view.isBusy}
						onPress={view.reject}
					>
						{view.labels.reject}
						{view.isRejecting && <Spinner />}
					</Button>
					<Button
						variant="primary"
						size="sm"
						isPending={view.isApproving}
						isDisabled={view.isBusy}
						onPress={view.approve}
					>
						{view.labels.approve}
						{view.isApproving && <Spinner />}
					</Button>
				</PermissionBox>
			)}
		</>
	)
}
