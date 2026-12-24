import { LayerSwatch } from "@web/components/features/map"
import { Checkbox, Popover } from "@web/components/ui"
import type { ReactElement } from "react"
import { useLayers } from "../_hooks/use-layers.ts"

export function LayersPopover(): ReactElement {
	const view = useLayers()

	return (
		<div className="absolute top-4 left-4 z-[6] max-[900px]:top-[112px] max-[900px]:left-3">
			<Popover
				label={view.panelLabel}
				trigger={view.trigger}
				triggerIcon="layers"
				triggerClassName="h-9 shadow-sm"
				className="w-[260px] max-w-[calc(100vw-24px)]"
			>
				{view.groups.map((group) => (
					<section key={group.id}>
						<h3 className="px-2 pt-2 pb-1 text-[12px] font-semibold text-text-faint">
							{group.title}
						</h3>
						{group.rows.map((row) => (
							<Checkbox
								key={row.key}
								isSelected={row.selected}
								onChange={(visible) => view.toggle(row.key, visible)}
							>
								<LayerSwatch kind={row.swatch} />
								<span className="min-w-0 flex-1 truncate">{row.label}</span>
								<span className="flex-none text-[13px] text-text-faint">{row.count}</span>
							</Checkbox>
						))}
					</section>
				))}
			</Popover>
		</div>
	)
}
