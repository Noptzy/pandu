import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { resetWelcome } from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import {
	mockFieldErrors,
	mockNetworkFailure,
	mockRateLimit,
	mockServerError,
	mockSession,
} from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { heading, next, openWelcome, recordSave } from "@web/test-utils/render-welcome"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

beforeEach(resetWelcome)

describe("kegagalan saat menyimpan", { timeout: 30_000 }, () => {
	it("shows a calm message for a rate limit with the wait time", async () => {
		mockRateLimit("/api/business", 30)
		apiServer.use(
			http.put("/api/business", () =>
				HttpResponse.json({}, { status: 429, headers: { "Retry-After": "30" } }),
			),
		)
		const { user } = await openWelcome()
		await reachSummary(user)
		await next(user, "Mulai pakai PANDU")
		expect(
			await screen.findByText("Terlalu sering mencoba. Coba lagi dalam 30 detik."),
		).toBeVisible()
		expect(screen.getByRole("button", { name: "Mulai pakai PANDU" })).not.toHaveAttribute(
			"data-pending",
		)
	})

	it("hides the server text of a 500 and lets the user try again", async () => {
		mockServerError("put", "/api/business")
		const { router, user } = await openWelcome()
		await reachSummary(user)
		await next(user, "Mulai pakai PANDU")
		expect(await screen.findByText("Layanan sedang bermasalah, coba lagi sebentar.")).toBeVisible()
		expect(screen.queryByText(/Rincian dari server/)).toBeNull()
		const saved = recordSave()
		await next(user, "Mulai pakai PANDU")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(saved.bodies).toHaveLength(1)
	})

	it("reports a dropped connection without claiming success", async () => {
		mockNetworkFailure("put", "/api/business")
		const { router, user } = await openWelcome()
		await reachSummary(user)
		await next(user, "Mulai pakai PANDU")
		expect(await screen.findByText("Layanan sedang bermasalah, coba lagi sebentar.")).toBeVisible()
		expect(router.state.location.pathname).toBe("/sambutan")
	})

	it("returns to the step of a field the server rejected and shows its message", async () => {
		mockFieldErrors("put", "/api/business", 422, "VALIDATION_FAILED", [
			{ location: "body.fnbType", code: "FNB_TYPE_UNKNOWN" },
		])
		const { user } = await openWelcome()
		await reachSummary(user)
		await next(user, "Mulai pakai PANDU")
		await heading(1)
		expect(screen.getByText("Pilih jenis usahamu.")).toBeVisible()
		expect(screen.getByText("Periksa jawabanmu")).toBeVisible()
		expect(screen.queryByText(/Rincian dari server/)).toBeNull()
	})

	it("sends one request when the button is pressed twice quickly", async () => {
		let calls = 0
		apiServer.use(
			http.put("/api/business", async () => {
				calls += 1
				await new Promise((resolve) => setTimeout(resolve, 150))
				mockSession(ONBOARDED_SESSION)
				return HttpResponse.json({ data: SAVED_BUSINESS })
			}),
		)
		const { router, user } = await openWelcome()
		await reachSummary(user)
		const button = screen.getByRole("button", { name: "Mulai pakai PANDU" })
		await user.dblClick(button)
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(calls).toBe(1)
	})

	it("shows a pending button while a slow save runs", async () => {
		apiServer.use(
			http.put("/api/business", async () => {
				await new Promise((resolve) => setTimeout(resolve, 300))
				mockSession(ONBOARDED_SESSION)
				return HttpResponse.json({ data: SAVED_BUSINESS })
			}),
		)
		const { user } = await openWelcome()
		await reachSummary(user)
		await next(user, "Mulai pakai PANDU")
		expect(screen.getByRole("button", { name: "Mulai pakai PANDU" })).toHaveAttribute(
			"data-pending",
			"true",
		)
		expect(screen.getByRole("button", { name: "Kembali" })).toBeDisabled()
	})
})

describe("daftar kecamatan", { timeout: 30_000 }, () => {
	it("disables the district list with a retry button when the list cannot load", async () => {
		mockSession(FRESH_SESSION)
		apiServer.use(http.get("/api/areas", () => HttpResponse.json({}, { status: 404 })))
		const router = renderAt("/sambutan")
		const user = userEvent.setup()
		await heading(0)
		await user.click(screen.getByRole("radio", { name: /^Sudah jalan Aku mau memantau/ }))
		expect(await screen.findByText("Daftar kecamatan belum bisa dimuat.")).toBeVisible()
		expect(screen.getByRole("button", { name: /Kecamatan lokasi/ })).toBeDisabled()
		mockThirtyAreas()
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		await waitFor(() =>
			expect(screen.getByRole("button", { name: /Kecamatan lokasi/ })).toBeEnabled(),
		)
		expect(router.state.location.pathname).toBe("/sambutan")
	})
})

async function reachSummary(user: ReturnType<typeof userEvent.setup>) {
	await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
	await next(user)
	await heading(1)
	await user.click(screen.getByRole("radio", { name: "Kedai kopi" }))
	await next(user)
	await next(user, "Lihat hasil")
	await heading(3)
}
