import type { Turn } from "./assistant-turns.ts"

export type TurnKind =
	"compare" | "fewest" | "explain" | "overview" | "production" | "stock" | "other" | "unknown"

const FEWEST_STEP = "Menghitung pesaing"
const STOCK_STEP = "Mengecek stok"

function mapKind(turn: Turn): TurnKind | null {
	if (!turn.map) return null
	const isFewest = turn.steps[0]?.title.startsWith(FEWEST_STEP) ?? false
	if (turn.map.compare.length > 1) return isFewest ? "fewest" : "compare"
	return areasOf(turn).length === 1 ? "explain" : "overview"
}

export function areasOf(turn: Turn): readonly number[] {
	if (!turn.map) return []
	if (turn.map.compare.length > 0) return turn.map.compare
	return turn.map.select === null ? [] : [turn.map.select]
}

export function kindOf(turn: Turn): TurnKind {
	if (turn.steps.length === 0) return "unknown"
	if (turn.production.length > 0) return "production"
	const [first] = turn.steps
	return mapKind(turn) ?? (first?.title.startsWith(STOCK_STEP) ? "stock" : "other")
}
