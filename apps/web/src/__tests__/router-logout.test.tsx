import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { authKeys } from "@web/libs/auth"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { openApp } from "@web/test-utils/open-app"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD_MS = 15000

afterEach(() => clearToasts())

describe("keluar dengan penjaga rute asli", { timeout: 45000 }, () => {
	async function pressLogout() {
		const user = userEvent.setup()
		await user.click(await screen.findByRole("button", { name: /^Menu usaha/ }))
		await user.click(await screen.findByRole("menuitem", { name: "Keluar" }))
	}

	it("tetap di halaman dan memberi tahu saat server gagal, lalu berhasil saat dicoba lagi", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		mockServerError("post", "/api/auth/logout")
		await pressLogout()
		expect(await screen.findByText("Belum berhasil keluar")).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/chat")
		expect(queryClient.getQueryData<typeof ONBOARDED_SESSION>(authKeys.session)?.user.id).toBe(
			ONBOARDED_SESSION.user.id,
		)
		expect(queryClient.getQueryData(["menu", "private"])).toEqual([1, 2, 3])
		const seen = recordBodies(
			"post",
			"/api/auth/logout",
			() => new HttpResponse(null, { status: 204 }),
		)
		await pressLogout()
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), {
			timeout: LOAD_MS,
		})
		expect(seen.bodies).toHaveLength(1)
		expect(queryClient.getQueryData(["menu", "private"])).toBeUndefined()
		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Masuk ke PANDU" },
				{ timeout: LOAD_MS },
			),
		).toBeInTheDocument()
		expect(toastStore.get().items.map((item) => item.title)).not.toContain("Sesi kamu sudah habis")
	})

	it("tetap di halaman saat jaringan putus dan tidak berpura-pura sudah keluar", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		mockNetworkFailure("post", "/api/auth/logout")
		await pressLogout()
		expect(await screen.findByText("Belum berhasil keluar")).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/chat")
		expect(queryClient.getQueryData<typeof ONBOARDED_SESSION>(authKeys.session)?.user.id).toBe(
			ONBOARDED_SESSION.user.id,
		)
		expect(screen.queryByText(/Layanan tidak terjangkau|Failed to fetch|fetch/i)).toBeNull()
	})

	it("menjaga kata-kata pesan tetap ramah tanpa menampilkan teks server", async () => {
		await openApp("/app/chat")
		mockServerError("post", "/api/auth/logout")
		await pressLogout()
		await screen.findByText("Belum berhasil keluar")
		expect(document.body).not.toHaveTextContent("Rincian dari server")
		expect(document.body).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
	})
})
