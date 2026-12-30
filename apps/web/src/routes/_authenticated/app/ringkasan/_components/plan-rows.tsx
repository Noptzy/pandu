import { MenuThumb } from "@web/components/features/menu"
import type { ReactElement } from "react"
import type { PlanRow } from "../_data/plan-card.ts"

export function PlanRows(props: { rows: readonly PlanRow[] }): ReactElement {
	return (
		<ul className="m-0 grid flex-1 list-none auto-rows-fr px-7 py-0 max-[640px]:px-4">
			{props.rows.map((row) => (
				<li
					key={row.id}
					className="grid grid-cols-[56px_minmax(0,1fr)_auto] items-center gap-4 border-border py-2.5 not-first:border-t"
				>
					<MenuThumb name={row.name} icon={row.icon} size="lg" />
					<span className="min-w-0">
						<b className="block text-[15px] leading-[22px] font-semibold [overflow-wrap:anywhere]">
							{row.name}
						</b>
						<small className="block text-[13px] leading-[18px] text-text-faint">{row.detail}</small>
					</span>
					<span className="text-right text-[14px] text-text-muted">
						<b className="text-[26px] leading-7 font-extrabold tracking-[-.03em] text-text">
							{row.quantity}
						</b>{" "}
						{row.unit}
					</span>
				</li>
			))}
		</ul>
	)
}
