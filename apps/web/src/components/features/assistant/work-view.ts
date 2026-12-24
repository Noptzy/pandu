import { ASSISTANT_COPY } from "./assistant-copy.ts"
import type { Turn, TurnStep } from "./assistant-turns.ts"
import { areasOf, kindOf, type TurnKind } from "./turn-kind.ts"

export type WorkView = {
	readonly label: string
	readonly isRunning: boolean
	readonly isOpen: boolean
	readonly steps: readonly TurnStep[]
}

const SCORE_STEP = "Mengambil skor "

const SUMMARIES: Record<TurnKind, (turn: Turn) => string> = {
	compare: (turn) => `Memeriksa ${areasOf(turn).length} kecamatan`,
	fewest: () => "Memeriksa 30 kecamatan",
	explain: (turn) => `Membaca skor ${turn.steps[0]?.title.replace(SCORE_STEP, "") ?? ""}`.trim(),
	overview: () => "Membuka peta skor",
	production: () => "Menghitung rencana besok",
	stock: firstTitle,
	other: firstTitle,
	unknown: firstTitle,
}

function firstTitle(turn: Turn): string {
	return turn.steps[0]?.title ?? ""
}

function currentIndex(steps: readonly TurnStep[]): number {
	const doing = steps.findIndex((step) => step.state === "doing")
	if (doing >= 0) return doing
	const next = steps.findIndex((step) => step.state === "todo")
	return next >= 0 ? next : steps.length - 1
}

export function toWorkView(turn: Turn): WorkView | null {
	const isRunning = turn.running && !turn.answer
	if (isRunning) {
		const current = currentIndex(turn.steps)
		return {
			label: turn.steps[current]?.title ?? ASSISTANT_COPY.reading,
			isRunning,
			isOpen: turn.stepsOpen,
			steps: turn.steps.slice(0, Math.max(0, current)),
		}
	}
	if (!turn.answer || turn.steps.length === 0) return null
	return {
		label: `${SUMMARIES[kindOf(turn)](turn)} dalam ${turn.steps.length} langkah`,
		isRunning,
		isOpen: turn.stepsOpen,
		steps: turn.steps,
	}
}
