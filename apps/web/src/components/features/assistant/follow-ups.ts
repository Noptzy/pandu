import type { AreaComparison, AreaSummary } from "@web/libs/api"
import { MODE_BUSINESS, modeOf } from "./answer-profile.ts"
import { byRank } from "./area-table-rows.ts"
import type { Turn } from "./assistant-turns.ts"
import { areasOf, kindOf, type TurnKind } from "./turn-kind.ts"

export type FollowUpFacts = {
	readonly turn: Turn
	readonly areas: readonly AreaSummary[]
	readonly comparison: AreaComparison | null
	readonly isGuest: boolean
}

const FEWEST = "Cari 3 area dengan pesaing paling sedikit"
const PRODUCTION = "Susun produksi besok"
const EXAMPLE = "Bandingkan Coblong, Lengkong, dan Sukajadi"
const PARTNER = "Kiaracondong"
const OTHER_PARTNER = "Coblong"
const COMPARED = 3

function compareNext({ comparison }: FollowUpFacts): readonly string[] {
	const winner = byRank(comparison?.areas ?? [])[0]
	const weakest = [...(winner?.factors ?? [])].sort((a, b) => a.value - b.value)[0]
	if (!winner || !weakest) return []
	return [`Kenapa nilai ${weakest.label.toLowerCase()} ${winner.name} rendah?`, FEWEST]
}

function fewestNext({ turn, areas }: FollowUpFacts): readonly string[] {
	const [first, second] = areasOf(turn).flatMap((id) => areas.find((area) => area.id === id) ?? [])
	if (!first || !second) return []
	return [
		`Bandingkan ${first.name} dan ${second.name}`,
		`Kenapa ${first.name} skornya ${first.score}?`,
	]
}

function explainNext({ turn, areas }: FollowUpFacts): readonly string[] {
	const [id] = areasOf(turn)
	const area = areas.find((item) => item.id === id)
	if (!area) return [FEWEST]
	const partner = area.name === PARTNER ? OTHER_PARTNER : PARTNER
	return [FEWEST, `Bandingkan ${area.name} dan ${partner}`]
}

function overviewNext({ turn, areas }: FollowUpFacts): readonly string[] {
	const [first, second, third] = byRank(areas).slice(0, COMPARED)
	if (!first || !second || !third) return []
	const business = MODE_BUSINESS[modeOf(turn.map)]
	return [
		`Bandingkan ${first.name}, ${second.name}, dan ${third.name} untuk ${business}`,
		`Kenapa ${first.name} skornya paling tinggi?`,
	]
}

function productionNext({ turn }: FollowUpFacts): readonly string[] {
	const skipped = turn.production
		.filter((row) => row.quantity === 0 && row.stock > 0)
		.sort((a, b) => b.stock - a.stock)[0]
	return skipped ? [`Kenapa ${skipped.name} tidak dibuat?`] : []
}

const NEXT: Record<TurnKind, (facts: FollowUpFacts) => readonly string[]> = {
	compare: compareNext,
	fewest: fewestNext,
	explain: explainNext,
	overview: overviewNext,
	production: productionNext,
	stock: () => [PRODUCTION],
	other: () => [],
	unknown: (facts) => [EXAMPLE, facts.isGuest ? FEWEST : PRODUCTION],
}

export function toFollowUps(facts: FollowUpFacts): readonly string[] {
	return NEXT[kindOf(facts.turn)](facts)
}
