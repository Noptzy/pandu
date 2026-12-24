import type { ReactElement } from "react"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { SkeletonPanel } from "./skeleton-panel.tsx"
import { SkeletonTopbar } from "./skeleton-topbar.tsx"

export function PetaSkeleton(): ReactElement {
	return (
		<div
			role="status"
			aria-busy="true"
			aria-label={PETA_COPY.loadingLabel}
			className="grid h-dvh grid-cols-[384px_minmax(0,1fr)] grid-rows-[64px_minmax(0,1fr)] overflow-hidden max-[1180px]:grid-cols-[336px_minmax(0,1fr)] max-[900px]:grid-cols-1 max-[900px]:grid-rows-[56px_minmax(0,1fr)]"
		>
			<SkeletonTopbar />
			<SkeletonPanel />
			<div className="relative min-h-0 min-w-0 bg-surface-2" />
		</div>
	)
}
