import { ScoreBar } from "@web/components/features/area"
import { Icon, PlainButton, TableRow } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { PriorityRowView } from "@web/routes/_authenticated/app/produksi/_data/priority-view.ts"
import type { MouseEvent, ReactElement } from "react"
import { Cell, Thumb } from "../list-table.tsx"
import { PriorityDetail } from "./priority-detail.tsx"

type RowProps = {
	row: PriorityRowView & { isOpen: boolean }
	onToggle: (id: string) => void
	onRowClick: (id: string, event: MouseEvent<HTMLElement>) => void
}

export function PriorityRow(props: RowProps): ReactElement {
	const { row } = props
	const detailId = `rincian-${row.id}`
	return (
		<>
			<TableRow
				onClick={(event) => props.onRowClick(row.id, event)}
				className={cn("cursor-pointer hover:bg-surface-2", !row.isMade && "text-text-faint")}
			>
				<Cell>
					<Thumb
						icon={row.icon}
						name={row.name}
						note={row.note}
						isWarning={row.isWarning}
						isMuted={!row.isMade}
					/>
				</Cell>
				<Cell className="max-[860px]:hidden">
					<span className="inline-flex items-center gap-3">
						{row.score}
						<ScoreBar
							scale={`scaleX(${row.fill})`}
							lead={row.isLead}
							className="w-24 max-[1100px]:w-14"
						/>
					</span>
				</Cell>
				<Cell className="text-right max-[860px]:hidden">{row.stock}</Cell>
				<Cell className="text-right max-[860px]:hidden">{row.dailySales}</Cell>
				<Cell className="text-right">
					{row.isMade && (
						<>
							<b className="text-[18px] font-semibold">{row.quantity}</b> {row.unit}
						</>
					)}
					{!row.isMade && "Tidak dibuat"}
				</Cell>
				<Cell className="w-14 text-right max-[860px]:w-auto">
					<PlainButton
						aria-label={`Hitungan ${row.name}`}
						aria-expanded={row.isOpen}
						aria-controls={(row.isOpen && detailId) || undefined}
						onPress={() => props.onToggle(row.id)}
						className="relative inline-grid size-8 place-items-center rounded-sm text-text-faint max-[860px]:-mx-2 pointer-coarse:before:absolute pointer-coarse:before:-inset-1.5"
					>
						<Icon
							name="right"
							className={cn("[transition:rotate_200ms_var(--ease-out)]", row.isOpen && "rotate-90")}
						/>
					</PlainButton>
				</Cell>
			</TableRow>
			{row.isOpen && <PriorityDetail id={detailId} entries={row.contributions} />}
		</>
	)
}
