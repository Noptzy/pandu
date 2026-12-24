import { AreaMap } from "@web/components/features/map"
import type { ReactElement } from "react"
import { usePetaMap } from "../_hooks/use-peta-map.ts"

export function PetaMap(): ReactElement {
	const view = usePetaMap()

	return (
		<>
			<div className="absolute inset-0">
				<AreaMap {...view.map} />
			</div>
			{view.note && (
				<p
					role="status"
					className="absolute top-4 left-1/2 z-[5] -translate-x-1/2 rounded-[10px] border border-border-strong bg-surface px-3 py-2 text-[13px] text-text-muted shadow-sm"
				>
					{view.note}
				</p>
			)}
		</>
	)
}
