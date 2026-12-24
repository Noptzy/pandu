import { assistantActions, assistantStore } from "@web/components/features/assistant"
import { AREA_SUMMARIES } from "@web/test-utils/api-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import { EXAMPLE_QUESTION } from "../example-turn.ts"
import { leaveLanding, openExample } from "../landing-entry.ts"

setupApiServer()

afterEach(() => assistantActions.clear())

const [base] = AREA_SUMMARIES

function mockAreas() {
	const names = ["Coblong", "Lengkong", "Sukajadi"]
	apiServer.use(
		http.get("/api/areas", () =>
			HttpResponse.json({ data: names.map((name, index) => ({ ...base, id: index + 1, name })) }),
		),
		http.get("/api/areas/compare", () => HttpResponse.json({ data: buildComparison([1, 2, 3]) })),
	)
}

const questions = () => assistantStore.get().turns.map((turn) => turn.question)

describe("openExample", () => {
	it("mengisi percakapan contoh lalu membersihkannya saat pergi", async () => {
		mockAreas()
		await openExample(createTestQueryClient())
		expect(questions()).toEqual([EXAMPLE_QUESTION])
		leaveLanding()
		await vi.waitFor(() => expect(questions()).toEqual([]))
	})

	it("tidak menimpa percakapan yang sudah ada", async () => {
		mockAreas()
		assistantActions.begin("Pertanyaanku")
		await openExample(createTestQueryClient())
		expect(questions()).toEqual(["Pertanyaanku"])
	})

	it("menyimpan percakapan yang dilanjutkan dari contoh", async () => {
		mockAreas()
		await openExample(createTestQueryClient())
		assistantActions.begin("Lalu di mana lagi?")
		assistantActions.hideExample()
		expect(questions()).toEqual([EXAMPLE_QUESTION, "Lalu di mana lagi?"])
	})

	it("membiarkan chat kosong saat server gagal", async () => {
		mockServerError("get", "/api/areas")
		await openExample(createTestQueryClient())
		expect(questions()).toEqual([])
	})
})
