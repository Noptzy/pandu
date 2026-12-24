import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { accountPromptStore } from "@web/routes/peta/_stores/account-prompt-store.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockDetail, mockDetailProblem } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AreaCard } from "../area-card.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	clearToasts()
	resetRouteApi()
	accountPromptStore.setState(() => ({ kind: null }))
	resetRouteApi({ area: 0 })
	mockDetail()
})

function setup(areaId = 0) {
	const { wrapper } = createPetaWrapper()
	return render(<AreaCard areaId={areaId} />, { wrapper })
}

describe("AreaCard saat jaringan atau server bermasalah", () => {
	it("memberi pesan ramah dan Coba lagi saat jaringan putus, tanpa teks teknis", async () => {
		apiServer.use(http.get("/api/areas/:id", () => HttpResponse.error()))
		setup()
		const alert = await screen.findByRole("alert", {}, { timeout: 8000 })
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(document.body).not.toHaveTextContent(/failed to fetch|network|ECONN/i)
		mockDetail()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByText(/Keyakinan data tinggi/)).toBeVisible()
	}, 12000)

	it("menyebut berapa detik harus menunggu saat 429 dan tetap menawarkan Coba lagi", async () => {
		apiServer.use(
			http.get("/api/areas/:id", () =>
				problemResponse({ status: 429, code: "TOO_MANY_REQUESTS", requestId: null }),
			),
		)
		setup()
		const alert = await screen.findByRole("alert")
		expect(alert).toHaveTextContent("Terlalu sering mencoba, tunggu sebentar.")
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeVisible()
		expect(document.body).not.toHaveTextContent("Rincian dari server.")
	})

	it("menyembunyikan teks server saat jawabannya bukan JSON", async () => {
		apiServer.use(
			http.get(
				"/api/areas/:id",
				() => new HttpResponse("<html>panic db.rs:42</html>", { status: 502 }),
			),
		)
		setup()
		const alert = await screen.findByRole("alert", {}, { timeout: 8000 })
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(document.body).not.toHaveTextContent("db.rs")
	}, 12000)

	it("tetap menampilkan judul kecamatan dan tombol tutup saat rincian gagal", async () => {
		mockDetailProblem(500, "INTERNAL_ERROR")
		setup()
		await screen.findByRole("alert", {}, { timeout: 8000 })
		expect(screen.getByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(screen.getByRole("button", { name: "Tutup rincian" })).toBeVisible()
	}, 12000)
})
