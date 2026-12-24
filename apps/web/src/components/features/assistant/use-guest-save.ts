import { useSuspenseQuery } from "@tanstack/react-query"
import { areaCompareQueryOptions } from "@web/libs/api"
import { MODE_BUSINESS, MODE_PROFILE, modeOf } from "./answer-profile.ts"
import { byRank } from "./area-table-rows.ts"
import { assistantActions } from "./assistant-store.ts"
import type { GuestChoice, Turn } from "./assistant-turns.ts"
import { areasOf } from "./turn-kind.ts"

export function useGuestSave(turn: Turn) {
	const mode = modeOf(turn.map)
	const comparison = useSuspenseQuery(
		areaCompareQueryOptions(areasOf(turn), MODE_PROFILE[mode]),
	).data
	const [best] = byRank(comparison.areas)
	const choose = (guestChoice: GuestChoice) => () =>
		assistantActions.update(turn.id, (item) => ({ ...item, guestChoice }))

	return {
		choice: turn.guestChoice,
		title: `Simpan ${best?.name ?? ""} ke daftar incaran?`,
		text: `Skor ${best?.score ?? ""} untuk ${MODE_BUSINESS[mode]}.`,
		save: choose("save"),
		skip: choose("skip"),
	}
}
