import { Bone } from "@web/components/features/area"
import type { ReactElement } from "react"
import { PAGE_COPY } from "../_constants/dashboard-copy.ts"

export function DashboardSkeleton(): ReactElement {
	return (
		<div
			role="status"
			aria-busy="true"
			aria-label={PAGE_COPY.loading}
			className="relative h-dvh min-h-[520px] overflow-hidden bg-surface-2 max-[860px]:h-[calc(100dvh-120px)]"
		>
			<Bone className="absolute top-4 left-4 h-[420px] w-[300px] rounded-lg max-[860px]:right-4 max-[860px]:h-16 max-[860px]:w-auto" />
			<Bone className="absolute top-4 right-4 bottom-4 w-[384px] rounded-lg max-[860px]:right-0 max-[860px]:bottom-0 max-[860px]:left-0 max-[860px]:top-auto max-[860px]:h-[58%] max-[860px]:w-auto" />
		</div>
	)
}
