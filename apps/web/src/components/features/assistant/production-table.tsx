import { TableBody, TableHead, TableRow } from "@web/components/ui"
import type { ReactElement } from "react"
import { AnswerCell, AnswerHead, AnswerTable } from "./answer-table.tsx"
import type { ProductionRowView } from "./production-rows.ts"

export function ProductionTable(props: { rows: readonly ProductionRowView[] }): ReactElement {
	return (
		<AnswerTable>
			<TableHead>
				<TableRow>
					<AnswerHead>Menu</AnswerHead>
					<AnswerHead isEnd>Stok</AnswerHead>
					<AnswerHead isEnd>Laku per hari</AnswerHead>
					<AnswerHead isEnd>Buat besok</AnswerHead>
				</TableRow>
			</TableHead>
			<TableBody>
				{props.rows.map((row) => (
					<TableRow key={row.name}>
						<AnswerCell className="font-semibold">{row.name}</AnswerCell>
						<AnswerCell isEnd>{row.stock}</AnswerCell>
						<AnswerCell isEnd>{row.dailySales}</AnswerCell>
						<AnswerCell isEnd className="font-bold">
							{row.quantity}
						</AnswerCell>
					</TableRow>
				))}
			</TableBody>
		</AnswerTable>
	)
}
