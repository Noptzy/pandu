import {
	IconButton,
	LetterMark,
	Table,
	TableBody,
	TableCell,
	TableColumnHeader,
	TableHead,
	TableRow,
	TableRowHeader,
} from "@web/components/ui"
import type { ReactElement } from "react"
import { CompareCell } from "./compare-cell.tsx"
import type { CompareView } from "./compare-view.ts"

type CompareTableProps = {
	view: CompareView
	label: string
	factorColumn: string
	winnerLabel: string
	onRemove: (areaId: number) => void
}

export function CompareTable(props: CompareTableProps): ReactElement {
	const view = props.view

	return (
		<Table aria-label={props.label} className="table-fixed text-[14px]">
			<TableHead>
				<TableRow>
					<TableColumnHeader className="w-[30%] max-[900px]:w-[24%] max-[900px]:px-1.5">
						<span className="sr-only">{props.factorColumn}</span>
					</TableColumnHeader>
					{view.columns.map((column) => (
						<TableColumnHeader
							key={column.id}
							highlighted={column.isWinner}
							className="max-[900px]:px-1.5 max-[900px]:text-[12px]"
						>
							<span className="flex items-center gap-1.5">
								<LetterMark letter={column.letter} />
								<span className="min-w-0 [overflow-wrap:anywhere]">
									{column.name}
									{column.isWinner && <span className="sr-only">, {props.winnerLabel}</span>}
								</span>
								<IconButton
									icon="x"
									aria-label={column.removeLabel}
									data-focus-target={column.removeTarget}
									onPress={() => props.onRemove(column.id)}
									className="size-[26px]"
								/>
							</span>
						</TableColumnHeader>
					))}
				</TableRow>
			</TableHead>
			<TableBody>
				{view.rows.map((row) => (
					<TableRow key={row.id}>
						<TableRowHeader className="[overflow-wrap:anywhere] max-[900px]:px-1.5 max-[900px]:text-[12px]">
							{row.label}
						</TableRowHeader>
						{row.cells.map((cell) => (
							<TableCell
								key={cell.id}
								highlighted={cell.id === view.winnerId}
								className="max-[900px]:px-1.5"
							>
								<CompareCell kind={row.kind} cell={cell} />
							</TableCell>
						))}
					</TableRow>
				))}
			</TableBody>
		</Table>
	)
}
