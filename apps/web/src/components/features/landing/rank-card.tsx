import type { ReactElement } from "react"

type RankCardProps = {
	areas: readonly { id: number; name: string; score: string }[]
	value: number | null
	onPick: (id: number) => void
}

export function RankCard(props: RankCardProps): ReactElement {
	return (
		<div className="p-5">
			<h2 className="text-[15px] font-bold">Peringkat teratas</h2>
			<ol className="m-0 mt-3 grid list-none gap-2 p-0">
				{props.areas.map((area, index) => (
					<li key={area.id}>
						<button
							type="button"
							aria-pressed={area.id === props.value}
							onClick={() => props.onPick(area.id)}
							className="grid min-h-14 w-full cursor-pointer grid-cols-[32px_minmax(0,1fr)_auto] items-center gap-3 rounded-[18px] border border-transparent bg-surface-2 px-3 text-left text-text [transition:background-color_160ms_ease,border-color_160ms_ease] hover:border-border-strong aria-pressed:bg-(--lime) aria-pressed:text-(--lime-ink)"
						>
							<span className="grid size-8 place-items-center rounded-full bg-surface text-[13px] font-bold text-text">
								{index + 1}
							</span>
							<span className="truncate font-semibold">{area.name}</span>
							<b className="text-[18px] font-extrabold">{area.score}</b>
						</button>
					</li>
				))}
			</ol>
		</div>
	)
}
