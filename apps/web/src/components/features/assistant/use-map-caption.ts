import { useQuery } from "@tanstack/react-query"
import { areaListQueryOptions } from "@web/libs/api"
import { useTheme } from "@web/libs/theme"
import { type AnswerMode, MODE_PROFILE, MODE_RIVAL } from "./answer-profile.ts"

export type MapCaption = { readonly name: string | null; readonly text: string }

const HINTS: Record<AnswerMode, string> = {
	kopi: `makin tinggi skornya. Titik kecil itu ${MODE_RIVAL.kopi}.`,
	makan: `makin tinggi skornya. Titik kecil itu ${MODE_RIVAL.makan}.`,
	sebaran: `makin padat ${MODE_RIVAL.sebaran}nya.`,
}

function hintOf(mode: AnswerMode, dark: boolean): string {
	const shade = dark ? "terang" : "tua"
	return `Makin ${shade} warnanya, ${HINTS[mode]}`
}

export function useMapCaption(mode: AnswerMode, pickedArea: number | null): MapCaption {
	const { dark } = useTheme()
	const areas = useQuery(areaListQueryOptions(MODE_PROFILE[mode]))
	const area = areas.data?.find((item) => item.id === pickedArea)
	if (!area) return { name: null, text: hintOf(mode, dark) }
	if (mode === "sebaran") {
		return { name: area.name, text: `, ${area.counts.total} ${MODE_RIVAL.sebaran}` }
	}
	return { name: area.name, text: `, skor ${area.score}, peringkat ${area.rank} dari 30` }
}
