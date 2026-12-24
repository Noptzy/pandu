import type { Approval, Conversation } from "@web/libs/api"

export const NOW = new Date("2026-12-24T05:00:00Z")

export function conversation(changes: Partial<Conversation> = {}): Conversation {
	return {
		id: "c1",
		title: "Bandingkan Coblong dan Lengkong",
		updatedAt: "2026-12-24T02:14:00Z",
		waiting: false,
		...changes,
	} as Conversation
}

export function decided(changes: Partial<Approval> = {}): Approval {
	return {
		id: "a1",
		kind: "save_watchlist",
		title: "Simpan Coblong ke daftar incaran",
		description: "Skor 54 untuk kedai kopi.",
		details: [],
		status: "approved",
		requestedAt: "2026-12-24T01:00:00Z",
		decidedAt: "2026-12-24T02:00:00Z",
		...changes,
	}
}
