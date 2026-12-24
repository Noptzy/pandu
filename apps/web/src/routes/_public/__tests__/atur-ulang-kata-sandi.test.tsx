import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { mockFieldErrors, mockSession, recordBodies } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { HttpResponse } from "msw"
import { afterEach, beforeEach, describe, expect, it } from "vitest"

setupApiServer()
beforeEach(() => mockSession(null))
afterEach(clearToasts)

const PATH = "/api/auth/reset-password"
const PASSWORD = "kata-sandi-baru-panjang"
const LOAD = { timeout: 10_000 }

function done() {
	return new HttpResponse(null, { status: 204 })
}

async function fill(url: string) {
	const router = renderAt(url)
	const box = await screen.findByLabelText("Kata sandi baru", {}, LOAD)
	const user = userEvent.setup()
	await user.type(box, `${PASSWORD}{Enter}`)
	return { router, user }
}

describe("halaman /atur-ulang-kata-sandi", { timeout: 30_000 }, () => {
	it.each([
		["fragmen", "/atur-ulang-kata-sandi#token=abc123"],
		["query", "/atur-ulang-kata-sandi?token=abc123"],
	])("membaca token dari %s lalu menghapusnya dari alamat", async (_name, url) => {
		const seen = recordBodies("post", PATH, done)
		const { router, user } = await fill(url)
		expect(router.state.location.href).toBe("/atur-ulang-kata-sandi")
		expect(router.history.length).toBe(1)
		expect(await screen.findByRole("heading", { name: "Kata sandi sudah diganti" })).toBeVisible()
		expect(seen.bodies).toEqual([{ token: "abc123", password: PASSWORD }])
		await user.click(screen.getByRole("link", { name: "Masuk" }))
		await waitFor(() => {
			expect(router.state.location.pathname).toBe("/masuk")
			expect(screen.queryByRole("heading", { name: "Kata sandi sudah diganti" })).toBeNull()
		}, LOAD)
	})

	it.each(["/atur-ulang-kata-sandi", "/atur-ulang-kata-sandi#token="])(
		"menyatakan tautan tidak lengkap pada %s",
		async (url) => {
			renderAt(url)
			expect(
				await screen.findByRole("heading", { name: "Tautan ini belum lengkap" }, LOAD),
			).toBeVisible()
			expect(screen.queryByLabelText("Kata sandi baru")).toBeNull()
		},
	)

	it("menawarkan tautan baru saat tautannya sudah tidak berlaku", async () => {
		mockFieldErrors("post", PATH, 422, "VALIDATION_FAILED", [
			{ location: "body.token", code: "RESET_TOKEN_INVALID" },
		])
		await fill("/atur-ulang-kata-sandi#token=basi")
		expect(await screen.findByText("Tautan ini sudah tidak berlaku")).toBeVisible()
		expect(screen.getByRole("link", { name: "Minta tautan baru" })).toBeVisible()
	})

	it("tetap terbuka untuk pengguna yang sedang masuk", async () => {
		mockSession(ONBOARDED_SESSION)
		renderAt("/atur-ulang-kata-sandi#token=abc123")
		expect(await screen.findByLabelText("Kata sandi baru", {}, LOAD)).toBeVisible()
	})
})
