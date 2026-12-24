import { LEGEND_COPY, LEGEND_LABEL, LEGEND_RAMPS } from "../_constants/legend-copy.ts"
import { usePetaView } from "./use-peta-view.ts"

export function useMapLegend() {
	const { mode } = usePetaView()
	const copy = LEGEND_COPY[mode]

	return {
		label: LEGEND_LABEL,
		title: copy.title,
		low: copy.low,
		high: copy.high,
		ramps: LEGEND_RAMPS,
	}
}
