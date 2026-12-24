import type { Approval, BusinessProfile, WatchlistItem } from "@web/libs/api"
import type { Priority } from "@web/routes/_authenticated/app/produksi/_apis/production.ts"
import { apiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"

export const NOW = new Date("2026-12-24T03:00:00Z")

function item(name: string, quantity: number, dailySales = 20): Priority["items"][number] {
	return {
		menuItemId: name,
		name,
		unit: "porsi",
		rank: 1,
		score: 0.8,
		stock: 4,
		dailySales,
		quantity,
		contributions: [],
	}
}

export const PRIORITY: Priority = {
	planDate: "2026-12-25",
	preset: "terlaris",
	periodDays: 30,
	salesRows: 214,
	totalQuantity: 118,
	items: [item("Cappuccino", 80), item("Roti Bakar", 38), item("Dimsum Ayam", 0)],
}

export const EMPTY_PRIORITY: Priority = {
	...PRIORITY,
	items: [],
	salesRows: 0,
	totalQuantity: 0,
}

export const NO_SALES_PRIORITY: Priority = {
	...PRIORITY,
	salesRows: 0,
	totalQuantity: 0,
	items: [item("Cappuccino", 0, 0)],
}

export const APPROVAL: Approval = {
	id: "a1",
	kind: "save_watchlist",
	title: "Simpan Coblong ke daftar incaran",
	description: "Coblong akan masuk daftar incaran setelah kamu setuju",
	details: [{ label: "Skor", value: "54" }],
	status: "pending",
	requestedAt: "2026-12-24T01:00:00Z",
}

export const APPROVED_PLAN: Approval = {
	...APPROVAL,
	id: "p1",
	kind: "save_production_plan",
	status: "approved",
	decidedAt: "2026-12-24T02:00:00Z",
}

export function watched(areaId: number): WatchlistItem {
	return {
		id: `w${areaId}`,
		areaId,
		areaName: `Kecamatan ${areaId}`,
		createdAt: "2026-12-20T01:00:00Z",
		profile: "kopi",
		rank: 1,
		savedBy: "owner",
		savedByName: "Rani Lestari",
		score: 60,
		verdict: "needs_field_check",
	}
}

type HomeData = {
	business?: BusinessProfile
	priority?: Priority
	watchlist?: WatchlistItem[]
	pending?: Approval[]
	decided?: Approval[]
}

export function mockHome(data: HomeData = {}): void {
	mockThirtyAreas()
	apiServer.use(
		http.get("/api/business", () => HttpResponse.json({ data: data.business ?? SAVED_BUSINESS })),
		http.get("/api/production/priority", () =>
			HttpResponse.json({ data: data.priority ?? PRIORITY }),
		),
		http.get("/api/watchlist", () => HttpResponse.json({ data: data.watchlist ?? [] })),
		http.get("/api/approvals", ({ request }) => {
			const decided = new URL(request.url).searchParams.get("status") === "decided"
			return HttpResponse.json({ data: (decided ? data.decided : data.pending) ?? [] })
		}),
	)
}
