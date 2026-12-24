import { TableBody, TableHead, TableRow } from "@web/components/ui"
import type { PriorityRowView } from "@web/routes/_authenticated/app/produksi/_data/priority-view.ts"
import type { MouseEvent, ReactElement } from "react"
import { HeadCell, ListTable } from "../list-table.tsx"
import { PriorityRow } from "./priority-row.tsx"

type TableProps = {
	rows: (PriorityRowView & { isOpen: boolean })[]
	onToggle: (id: string) => void
	onRowClick: (id: string, event: MouseEvent<HTMLElement>) => void
}

export function PriorityTable(props: TableProps): ReactElement {
	return (
		<ListTable label="Prioritas produksi besok">
			<TableHead>
				<TableRow>
					<HeadCell>Menu</HeadCell>
					<HeadCell className="max-[860px]:hidden">Skor</HeadCell>
					<HeadCell className="text-right max-[860px]:hidden">Stok</HeadCell>
					<HeadCell className="text-right max-[860px]:hidden">Laku per hari</HeadCell>
					<HeadCell className="text-right">Buat besok</HeadCell>
					<HeadCell>
						<span className="sr-only">Rincian</span>
					</HeadCell>
				</TableRow>
			</TableHead>
			<TableBody>
				{props.rows.map((row) => (
					<PriorityRow
						key={row.id}
						row={row}
						onToggle={props.onToggle}
						onRowClick={props.onRowClick}
					/>
				))}
			</TableBody>
		</ListTable>
	)
}
