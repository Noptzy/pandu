import { mockDashboardApi } from "@web/routes/_authenticated/app/peta/__tests__/dashboard-harness.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { delay, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { loadDashboardMap } from "../dashboard-loader.ts"

vi.mock("@web/components/features/map/map-controller.ts", () => ({}))

setupApiServer()

describe("loadDashboardMap", () => {
	it("memuat skor dan batas kecamatan", async () => {
		mockDashboardApi()
		const client = createTestQueryClient()
		await loadDashboardMap(client)
		expect(client.getQueryData(["areas", "list", "coffee"])).toHaveLength(30)
		expect(client.getQueryData(["map", "areas"])).toBeDefined()
	})

	it("tidak menunggu profil usaha dan daftar incaran yang menggantung", async () => {
		mockDashboardApi()
		apiServer.use(
			http.get("/api/business", () => delay("infinite")),
			http.get("/api/watchlist", () => delay("infinite")),
		)
		await expect(loadDashboardMap(createTestQueryClient())).resolves.toBeUndefined()
	})

	it("gagal saat data peta gagal", async () => {
		mockDashboardApi()
		mockServerError("get", "/api/map/points")
		await expect(loadDashboardMap(createTestQueryClient())).rejects.toBeDefined()
	})
})
