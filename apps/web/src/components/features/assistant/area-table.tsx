import { ScoreBar } from "@web/components/features/area"
import { LetterMark, TableBody, TableHead, TableRow } from "@web/components/ui"
import type { ReactElement } from "react"
import type { AnswerMode } from "./answer-profile.ts"
import { AnswerCell, AnswerHead, AnswerTable } from "./answer-table.tsx"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import { useAreaTable } from "./use-area-table.ts"

export function AreaTableSkeleton(): ReactElement {
	return (
		<div role="status" aria-label={ASSISTANT_COPY.tableLoading} className="grid gap-5 py-2">
			<span className="h-3 w-1/2 rounded-[4px] bg-surface-3" />
			<span className="h-3 rounded-[4px] bg-surface-3" />
			<span className="h-3 rounded-[4px] bg-surface-3" />
		</div>
	)
}

type AreaTableProps = {
	ids: readonly number[]
	mode: AnswerMode
	hasLetters: boolean
}

export function AreaTable(props: AreaTableProps): ReactElement {
	const view = useAreaTable(props.ids, props.mode)
	return (
		<AnswerTable>
			<TableHead>
				<TableRow>
					<AnswerHead>Kecamatan</AnswerHead>
					<AnswerHead>Skor</AnswerHead>
					<AnswerHead isEnd>Pesaing</AnswerHead>
					<AnswerHead isEnd>Calon pelanggan</AnswerHead>
				</TableRow>
			</TableHead>
			<TableBody>
				{view.rows.map((row) => (
					<TableRow key={row.id} className={(row.isLead && "text-accent") || undefined}>
						<AnswerCell className="font-semibold">
							{props.hasLetters && <LetterMark letter={row.letter} size="sm" className="mr-2" />}
							{row.name}
						</AnswerCell>
						<AnswerCell>
							<ScoreBar
								scale={row.scale}
								lead={row.isLead}
								className="mr-2.5 inline-block w-[88px] align-middle max-[860px]:w-12 max-[480px]:hidden group-data-[narrow]/chat:w-12"
							/>
							{row.score}
						</AnswerCell>
						<AnswerCell isEnd>{row.rivals}</AnswerCell>
						<AnswerCell isEnd>{row.customers}</AnswerCell>
					</TableRow>
				))}
			</TableBody>
		</AnswerTable>
	)
}
