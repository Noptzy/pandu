import type { QueryClient } from "@tanstack/react-query"
import {
	AREA_PROFILE,
	type AreaComparison,
	type AreaFactor,
	type AreaSummary,
	areaCompareQueryOptions,
	areaListQueryOptions,
	type ConversationTurn,
} from "@web/libs/api"
import { formatWhole } from "@web/utils/number-format.ts"
import { lowerFirst } from "@web/utils/text-case.ts"

const COMPETITION_KEY = "competition"

const EXAMPLE_AREAS = ["Coblong", "Lengkong", "Sukajadi"] as const

export const EXAMPLE_QUESTION = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi"

function idsOf(areas: readonly AreaSummary[]): readonly number[] {
	return EXAMPLE_AREAS.flatMap((name) => areas.find((area) => area.name === name)?.id ?? [])
}

function named(factor: AreaFactor): string {
	return `${lowerFirst(factor.label)} (${formatWhole(factor.value)})`
}

function weakPoint(factor: AreaFactor, cafes: number): string {
	if (factor.key !== COMPETITION_KEY) return named(factor)
	return `${lowerFirst(factor.label)}, nilainya cuma ${formatWhole(factor.value)} karena sudah ada ${formatWhole(cafes)} kafe di sana`
}

export function toExampleTurn(comparison: AreaComparison): ConversationTurn | null {
	const winner = comparison.areas.find((area) => area.id === comparison.winner.id)
	const factors = [...(winner?.factors ?? [])].sort((a, b) => b.value - a.value)
	const [best, second] = factors
	const worst = factors.at(-1)
	if (!winner || !best || !second || !worst) return null
	return {
		id: "contoh-landing",
		createdAt: "2026-12-01T00:00:00Z",
		question: EXAMPLE_QUESTION,
		answer: [
			`Dari ketiganya, **${winner.name}** paling cocok untuk kedai kopi.`,
			`Kuatnya di ${named(best)} dan ${named(second)}. Yang perlu kamu waspadai ${weakPoint(worst, winner.counts.cafe)}.`,
		].join("\n\n"),
		mode: "local",
		steps: [
			{ title: "Mencari kecamatan", status: "done", detail: EXAMPLE_AREAS.join(", ") },
			{ title: "Menghitung skor kedai kopi", status: "done", detail: "Enam faktor tiap kecamatan" },
			{ title: "Membandingkan 3 kecamatan", status: "done", detail: `${winner.name} teratas` },
		],
		map: { mode: "kopi", select: winner.id, compare: comparison.areas.map((area) => area.id) },
		production: [],
		approvals: [],
	}
}

export async function loadExampleTurn(client: QueryClient): Promise<ConversationTurn | null> {
	const areas = await client.ensureQueryData(areaListQueryOptions(AREA_PROFILE.coffee))
	const ids = idsOf(areas)
	if (ids.length !== EXAMPLE_AREAS.length) return null
	return toExampleTurn(
		await client.ensureQueryData(areaCompareQueryOptions(ids, AREA_PROFILE.coffee)),
	)
}
