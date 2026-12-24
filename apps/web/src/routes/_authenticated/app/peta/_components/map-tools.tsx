import { LayerSwatch } from "@web/components/features/map"
import { Button, Checkbox, IconButton, Input, Segmented } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { TOOLS_COPY } from "../_constants/dashboard-copy.ts"
import { useMapTools } from "../_hooks/use-map-tools.ts"

const FRAME = [
	"absolute top-4 left-4 z-10 max-h-[calc(100%-32px)] w-[300px] overflow-auto rounded-lg border border-border bg-surface shadow-md",
	"max-[860px]:top-3 max-[860px]:right-3 max-[860px]:left-3 max-[860px]:z-20 max-[860px]:w-auto",
]

const RAMP_BACKGROUND = ["bg-score-0", "bg-score-1", "bg-score-2", "bg-score-3", "bg-score-4"]

export function MapTools(): ReactElement {
	const view = useMapTools()
	const extra = cn("border-t border-border px-4 py-3.5", !view.layersOpen && "max-[860px]:hidden")

	return (
		<aside aria-label={TOOLS_COPY.label} className={cn(FRAME)}>
			<div className="px-4 py-3.5">
				<div className="flex items-center gap-2">
					<Input
						label={TOOLS_COPY.searchLabel}
						hideLabel
						icon="search"
						placeholder={TOOLS_COPY.searchLabel}
						autoComplete="off"
						value={view.searchText}
						onChange={view.setSearchText}
						onKeyDown={view.onSearchKey}
						className="min-w-0 flex-1"
					/>
					<IconButton
						icon="sliders"
						bordered
						aria-label={TOOLS_COPY.layersToggle}
						aria-expanded={view.layersOpen}
						onPress={view.toggleLayers}
						className="hidden size-[38px] max-[860px]:grid"
					/>
				</div>
				{view.results.length > 0 && (
					<ul className="m-0 mt-1.5 grid list-none gap-0.5 p-0">
						{view.results.map((result) => (
							<li key={result.id}>
								<Button
									variant="ghost"
									onPress={() => view.pick(result.id)}
									className="h-[38px] w-full justify-between px-2.5 text-text pointer-coarse:h-11"
								>
									<span className="min-w-0 truncate">{result.name}</span>
									<span className="text-[13px] font-normal text-text-faint">{result.score}</span>
								</Button>
							</li>
						))}
					</ul>
				)}
				{view.emptyText && (
					<p
						role="status"
						className="px-2.5 pt-3 text-[13px] text-text-faint [overflow-wrap:anywhere]"
					>
						{view.emptyText}
					</p>
				)}
			</div>
			<div className={extra}>
				<p className="mb-2 text-[12px] font-semibold text-text-faint">{TOOLS_COPY.colorTitle}</p>
				<Segmented
					label={TOOLS_COPY.colorTitle}
					items={view.profiles}
					value={view.mode}
					onChange={view.setMode}
					full
				/>
				<div aria-hidden="true" className="mt-3 grid grid-cols-5 gap-0.5">
					{view.ramps.map((ramp) => (
						<span
							key={ramp}
							className={cn(
								"block h-2.5 first:rounded-l-[3px] last:rounded-r-[3px]",
								RAMP_BACKGROUND[ramp],
							)}
						/>
					))}
				</div>
				<div className="mt-1.5 flex justify-between gap-3 text-[11px] text-text-faint">
					<span>{view.low}</span>
					<span>{view.high}</span>
				</div>
			</div>
			<div className={extra}>
				<p className="mb-2 text-[12px] font-semibold text-text-faint">{TOOLS_COPY.layersTitle}</p>
				<div className="-mx-2">
					{view.layers.map((row) => (
						<Checkbox
							key={row.key}
							isSelected={row.selected}
							onChange={(visible) => view.setLayer(row.key, visible)}
						>
							<LayerSwatch kind={row.swatch} />
							<span className="min-w-0 flex-1 truncate">{row.label}</span>
							<span className="flex-none text-[13px] text-text-faint">{row.count}</span>
						</Checkbox>
					))}
				</div>
			</div>
		</aside>
	)
}
