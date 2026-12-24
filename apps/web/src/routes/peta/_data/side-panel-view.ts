import { type MethodProfile, MIN_COMPARE, PROFILE_LABELS } from "@web/components/features/area"
import type { AreaSummary } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { MODE_COPY, type PetaMode } from "../_constants/modes.ts"
import { PANEL_KIND, type PanelKind } from "../_constants/panel-kind.ts"
import type { PanelView } from "../_stores/map-store.ts"

export type SelectionSummaryView = {
	readonly id: number
	readonly title: string
	readonly rankLine: string
	readonly value: string
	readonly unit: string
	readonly verdict: string | null
}

export type PanelPromptView = {
	readonly title: string
	readonly hint: string
	readonly actionLabel: string
	readonly onAction: (() => void) | null
}

export type AreaSelection = "none" | "known" | "unknown"

export function selectionOf(
	areaId: number | null,
	summaries: readonly AreaSummary[],
): AreaSelection {
	if (areaId === null) return "none"
	return summaries.some((summary) => summary.id === areaId) ? "known" : "unknown"
}

export function panelKind(
	panelView: PanelView,
	compareCount: number,
	selection: AreaSelection,
): PanelKind {
	if (panelView === "compare" && compareCount >= MIN_COMPARE) return PANEL_KIND.compare
	if (selection === "known") return PANEL_KIND.detail
	return selection === "unknown" ? PANEL_KIND.missing : PANEL_KIND.empty
}

export function toSelectionSummary(
	summary: AreaSummary,
	total: number,
	mode: PetaMode,
	profile: MethodProfile,
): SelectionSummaryView {
	if (mode === "sebaran") {
		return {
			id: summary.id,
			title: summary.name,
			rankLine: `Terpadat ke-${summary.densityRank} dari ${total} kecamatan`,
			value: formatWhole(summary.densityPerKm2),
			unit: MODE_COPY.sebaran.valueCaption ?? "",
			verdict: null,
		}
	}
	return {
		id: summary.id,
		title: summary.name,
		rankLine: `Peringkat ${summary.rank} dari ${total} untuk ${PROFILE_LABELS[profile]}`,
		value: formatWhole(summary.score),
		unit: "dari 100",
		verdict: summary.verdictLabel,
	}
}
