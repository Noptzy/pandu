import { topAreas } from "@web/components/features/area-shapes"
import type { ArtArea } from "@web/components/features/auth"
import type { AreaMode } from "@web/components/features/map"
import { AREA_PROFILE, type AreaDetail, type AreaSummary } from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { PROFILE_COPY } from "../_constants/profile-copy.ts"
import { PREVIEW_COPY } from "../_constants/welcome-copy.ts"
import type { WelcomeAnswers } from "../_constants/welcome-values.ts"
import { profileOf } from "./profile.ts"
import { selectedArea, TOP_COUNT } from "./summary-rows.ts"

export type PreviewView = {
	readonly mode: AreaMode
	readonly mapLabel: string
	readonly focusId: number | null
	readonly title: string
	readonly text: string
	readonly top: readonly ArtArea[]
}

type PreviewInput = {
	readonly answers: WelcomeAnswers
	readonly areas: readonly AreaSummary[] | undefined
	readonly detail: AreaDetail | undefined
}

function modeOf(answers: WelcomeAnswers): AreaMode {
	if (answers.fnbType === null) return "sebaran"
	return profileOf(answers.fnbType) === AREA_PROFILE.eatery ? "makan" : "kopi"
}

function areaText(isScored: boolean, business: string, detail: AreaDetail | undefined): string {
	if (!detail) return ""
	const { cafe, restaurant } = detail.counts
	const counts = `Ada ${formatWhole(cafe)} kafe dan ${formatWhole(restaurant)} restoran di kecamatan ini.`
	return isScored ? `${counts} Skornya ${formatWhole(detail.score)} untuk ${business}.` : counts
}

export function buildPreview(input: PreviewInput): PreviewView {
	const { answers, areas, detail } = input
	const area = selectedArea(answers, areas)
	const isScored = answers.fnbType !== null
	const business = PROFILE_COPY[profileOf(answers.fnbType)].name
	const plainTitle = isScored ? `Skor tertinggi untuk ${business}` : PREVIEW_COPY.defaultTitle
	const plainText = isScored ? PREVIEW_COPY.scoredText : PREVIEW_COPY.defaultText
	return {
		mode: modeOf(answers),
		mapLabel: isScored ? `${PREVIEW_COPY.scoreMap} ${business}` : PREVIEW_COPY.densityMap,
		focusId: area?.id ?? null,
		title: area ? `Usahamu di ${area.name}` : plainTitle,
		text: area ? areaText(isScored, business, detail) : plainText,
		top: isScored ? topAreas(areas ?? [], TOP_COUNT) : [],
	}
}
