import type { AreaMapController } from "@web/components/features/map"
import { type BusinessProfile, type WatchlistItem, watchlistQueryOptions } from "@web/libs/api"
import { businessQueryOptions } from "@web/libs/auth"
import {
	controllerActions,
	controllerStore,
} from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { HttpResponse, http } from "msw"
import { vi } from "vitest"
import { dashboardActions } from "../_stores/dashboard-store.ts"

export const BUSINESS: BusinessProfile = { ...SAVED_BUSINESS, areaId: 3 }

export function watchlistItem(overrides: Partial<WatchlistItem> = {}): WatchlistItem {
	return {
		id: "w-1",
		areaId: 11,
		areaName: "Coblong",
		profile: "kopi",
		note: "Dekat kampus",
		rank: 12,
		score: 54,
		verdict: "needs_field_check",
		savedBy: "owner",
		savedByName: "Rani Lestari",
		createdAt: "2026-12-20T08:00:00Z",
		...overrides,
	}
}

type Options = { business?: BusinessProfile; watchlist?: WatchlistItem[] }

export function mockDashboardApi(options: Options = {}) {
	const state = {
		items: [...(options.watchlist ?? [])],
		saved: [] as unknown[],
		removed: [] as string[],
	}
	mockPetaApi()
	apiServer.use(
		http.get("/api/business", () => HttpResponse.json({ data: options.business ?? BUSINESS })),
		http.get("/api/watchlist", () => HttpResponse.json({ data: state.items })),
		http.post("/api/watchlist", async ({ request }) => {
			const body = (await request.json()) as { areaId: number; profile: "kopi" | "makan" }
			state.saved.push(body)
			const item = watchlistItem({ id: "w-new", areaId: body.areaId, areaName: "Cibeunying Kidul" })
			state.items = [item, ...state.items]
			return HttpResponse.json({ data: item }, { status: 201 })
		}),
		http.delete("/api/watchlist/:id", ({ params }) => {
			state.removed.push(String(params.id))
			state.items = state.items.filter((item) => item.id !== params.id)
			return new HttpResponse(null, { status: 204 })
		}),
	)
	return state
}

export function failWith(method: "get" | "post" | "delete", path: string, status: number) {
	apiServer.use(
		http[method](path, () =>
			problemResponse({ status, code: status === 404 ? "NOT_FOUND" : "CONFLICT" }),
		),
	)
}

export function dashboardClient(options: Options = {}) {
	const client = createPetaWrapper()
	client.queryClient.setQueryData(businessQueryOptions().queryKey, options.business ?? BUSINESS)
	client.queryClient.setQueryData(watchlistQueryOptions().queryKey, options.watchlist ?? [])
	return client
}

export function fakeController(initial: number | null = null) {
	let selected = initial
	const controller = {
		select: vi.fn((id: number | null) => {
			selected = id
		}),
		selected: vi.fn(() => selected),
		home: vi.fn(),
		letters: vi.fn(),
	}
	controllerStore.setState(() => ({ controller: controller as unknown as AreaMapController }))
	return controller
}

export function nextSearch(previous: Record<string, unknown> = {}): unknown {
	const call = routeApiState.navigate.mock.lastCall?.[0] as
		| { search: (value: Record<string, unknown>) => unknown }
		| undefined
	return call ? JSON.parse(JSON.stringify(call.search(previous))) : null
}

export function resetDashboard(search: Record<string, unknown> = {}) {
	mapActions.reset()
	dashboardActions.reset()
	controllerActions.clear()
	resetRouteApi(search)
}
