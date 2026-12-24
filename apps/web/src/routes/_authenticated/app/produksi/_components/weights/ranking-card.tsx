import { ScoreBar } from "@web/components/features/area"
import { Card, CardBody, CardHeader, LetterMark, LoadingLines } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { RankingRow } from "@web/routes/_authenticated/app/produksi/_data/ranking-preview.ts"
import type { ReactElement } from "react"

const RANK_TONES = ["soft", "solid"] as const

type RankingProps = {
	rows: RankingRow[]
	notice: string | null
	isLoading: boolean
}

export function RankingCard(props: RankingProps): ReactElement {
	return (
		<Card className="overflow-hidden">
			<CardHeader title="Urutan dengan bobot ini" description="Dibanding fokus terlaris" />
			{props.isLoading && <LoadingLines label="Menghitung urutan menu…" />}
			{props.notice && <CardBody className="text-text-muted">{props.notice}</CardBody>}
			{props.rows.length > 0 && (
				<CardBody>
					<ol aria-label="Urutan menu" className="m-0 list-none p-0">
						{props.rows.map((row) => (
							<li
								key={row.id}
								className="grid h-11 grid-cols-[24px_minmax(0,1fr)_72px_36px_52px] items-center gap-3 border-border not-first:border-t"
							>
								<LetterMark letter={String(row.rank)} tone={RANK_TONES[Number(row.isLead)]} />
								<span className="truncate font-semibold" title={row.name}>
									{row.name}
								</span>
								<ScoreBar scale={`scaleX(${row.fill})`} lead={row.isLead} />
								<b className="text-right font-semibold">{row.score}</b>
								<small
									className={cn(
										"text-right text-[12px] text-text-faint",
										row.hasRisen && "font-semibold text-success",
									)}
								>
									{row.movement}
								</small>
							</li>
						))}
					</ol>
				</CardBody>
			)}
		</Card>
	)
}
