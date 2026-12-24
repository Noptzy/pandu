import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import {
	fillLoginEmail,
	MAP_MOCK,
	passwordBox,
	STRONG_PASSWORD,
	sessionResponse,
} from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { loginCooldown } from "@web/routes/_public/masuk/_stores/login-cooldown.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import {
	mockFieldErrors,
	mockNetworkFailure,
	mockRateLimit,
	mockServerError,
} from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => {
	clearToasts()
	loginCooldown.clear()
})

const LOGIN = "/api/auth/login"

async function signIn(url = "/masuk") {
	const user = userEvent.setup()
	const router = renderAt(url)
	await fillLoginEmail(user)
	await user.type(passwordBox(), STRONG_PASSWORD)
	return { user, router }
}

describe("formulir masuk saat gagal", { timeout: 20_000 }, () => {
	it("menampilkan pesan salah masuk tanpa teks server", async () => {
		mockFieldErrors("post", LOGIN, 401, "UNAUTHORIZED", [])
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Email atau kata sandi salah. Periksa lagi lalu coba masuk.",
		)
		expect(screen.queryByText("Rincian dari server.")).toBeNull()
		expect(screen.getByRole("button", { name: "Masuk" })).not.toHaveAttribute("data-pending")
	})

	it("menampilkan galat 422 pada kolom kata sandi", async () => {
		mockFieldErrors("post", LOGIN, 422, "VALIDATION_FAILED", [
			{ location: "body.password", code: "PASSWORD_REQUIRED" },
		])
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		expect(await screen.findByText("Tulis kata sandimu dulu.")).toBeInTheDocument()
		expect(passwordBox()).toHaveFocus()
	})

	it("menampilkan galat 422 soal email pada kolom email", async () => {
		mockFieldErrors("post", LOGIN, 422, "VALIDATION_FAILED", [
			{ location: "body.email", code: "EMAIL_INVALID" },
		])
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		expect(await screen.findByText("Tulis email dengan format nama@domain.id")).toBeInTheDocument()
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveFocus()
	})

	it("menampilkan pesan umum saat jaringan putus dan tetap bisa dicoba lagi", async () => {
		mockNetworkFailure("post", LOGIN)
		const { user, router } = await signIn()
		await user.keyboard("{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(router.state.location.pathname).toBe("/masuk")
		apiServer.use(http.post(LOGIN, () => sessionResponse()))
		await user.keyboard("{Enter}")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		await waitFor(() => expect(router.state.status).toBe("idle"), { timeout: 10_000 })
	})

	it("tidak membocorkan teks server saat galat 500", async () => {
		mockServerError("post", LOGIN)
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(document.body.textContent).not.toContain("Rincian dari server.")
		expect(document.body.textContent).not.toContain("INTERNAL_ERROR")
	})

	it("mengunci tombol dengan hitung mundur dari Retry-After dan tidak mengirim saat terkunci", async () => {
		let calls = 0
		apiServer.use(
			http.post(LOGIN, () => {
				calls += 1
				return new Response(null, { status: 429, headers: { "Retry-After": "3" } })
			}),
		)
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		const locked = await screen.findByRole("button", { name: /^Coba lagi dalam \d+ detik$/ })
		expect(locked).toBeDisabled()
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Terlalu sering mencoba. Tombolnya aktif lagi sebentar lagi.",
		)
		expect(document.body.textContent).not.toContain("Rincian dari server.")
		await user.keyboard("{Enter}")
		expect(calls).toBe(1)
	})

	it("membuka kunci tombol saat hitungan habis dan kembali menawarkan Masuk", async () => {
		mockRateLimit(LOGIN, 1)
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		await screen.findByRole("button", { name: /^Coba lagi dalam/ })
		expect(await screen.findByRole("button", { name: "Masuk" }, { timeout: 4000 })).toBeEnabled()
		apiServer.use(http.post(LOGIN, () => sessionResponse()))
		await user.keyboard("{Enter}")
		await waitFor(() => expect(loginCooldown.store.get().remaining).toBe(0))
	})

	it("memberi jeda singkat bila server lupa menyebut Retry-After", async () => {
		apiServer.use(http.post(LOGIN, () => new Response(null, { status: 429 })))
		const { user } = await signIn()
		await user.keyboard("{Enter}")
		expect(
			await screen.findByRole("button", { name: /^Coba lagi dalam \d+ detik$/ }),
		).toBeDisabled()
	})
})
