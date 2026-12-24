import { QueryClient } from "@tanstack/react-query"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { countCalls } from "@web/test-utils/count-calls.ts"
import { delay, HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { LOADER_DEADLINE_MS, loadPetaData, loadPetaList } from "../peta-loader.ts"

setupApiServer()

describe("loadPetaData", () => {
	it("menghangatkan dua daftar profil, batas kecamatan, dan titik usaha", async () => {
		const client = new QueryClient()
		const areaCalls = countCalls("/api/areas", () => HttpResponse.json({ data: [] }))

		await loadPetaData(client)

		expect(areaCalls.map((url) => url.searchParams.get("profile")).sort()).toEqual([
			"coffee",
			"eatery",
		])
		expect(client.getQueryCache().getAll()).toHaveLength(4)
	})

	it("tidak memuat ulang data yang sudah segar", async () => {
		const client = new QueryClient()
		await loadPetaData(client)
		const areaCalls = countCalls("/api/areas", () => HttpResponse.json({ data: [] }))

		await loadPetaData(client)

		expect(areaCalls).toHaveLength(0)
	})

	it("menolak bila satu kueri gagal agar halaman galat tampil", async () => {
		apiServer.use(
			http.get("/api/map/areas", () => problemResponse({ status: 404, code: "NOT_FOUND" })),
		)
		await expect(loadPetaData(new QueryClient())).rejects.toMatchObject({ status: 404 })
	})
})

describe("loadPetaData dalam keadaan terburuk", () => {
	afterEach(() => {
		vi.useRealTimers()
	})

	it("memakai batas sepuluh detik, jauh di bawah 48 detik pengulangan lama", () => {
		expect(LOADER_DEADLINE_MS).toBe(10_000)
	})

	it("menyerah setelah batas loader bila server tidak menjawab, tanpa mengulang", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		const calls = countCalls("/api/areas", () => HttpResponse.json({ data: [] }))
		apiServer.use(
			http.get("/api/map/areas", async () => {
				await delay("infinite")
				return HttpResponse.json({})
			}),
		)
		const failure = loadPetaData(new QueryClient()).catch((error: unknown) => error)
		await vi.advanceTimersByTimeAsync(LOADER_DEADLINE_MS)
		expect(await failure).toMatchObject({ name: "NetworkError", reason: "timeout" })
		expect(calls.length).toBeLessThanOrEqual(2)
	})

	it("menghangatkan potongan peta tanpa menunggunya dan tanpa galat bila gagal dimuat", async () => {
		await expect(loadPetaData(new QueryClient())).resolves.toBeUndefined()
	})
})

describe("loadPetaList", () => {
	it("tidak menahan halaman saat data peta lambat atau gagal", async () => {
		apiServer.use(
			http.get("/api/map/points", async () => {
				await delay("infinite")
				return HttpResponse.json({})
			}),
			http.get("/api/map/areas", () => problemResponse({ status: 404, code: "NOT_FOUND" })),
		)

		await expect(loadPetaList(new QueryClient())).resolves.toBeUndefined()
	})

	it("menolak bila daftar kecamatan gagal agar halaman galat tampil", async () => {
		apiServer.use(http.get("/api/areas", () => problemResponse({ status: 404, code: "NOT_FOUND" })))

		await expect(loadPetaList(new QueryClient())).rejects.toMatchObject({ status: 404 })
	})
})
