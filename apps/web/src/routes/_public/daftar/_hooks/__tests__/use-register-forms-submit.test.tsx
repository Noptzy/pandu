import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui/toast-store.ts"
import {
	createdResponse,
	expectWelcome,
	goToBusinessStep,
	MAP_MOCK,
	REGISTER_VALUES,
	submitBusiness,
} from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { registerCooldown } from "@web/routes/_public/daftar/_stores/register-cooldown.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures.ts"
import {
	mockFieldErrors,
	mockNetworkFailure,
	mockRateLimit,
	mockServerError,
	recordBodies,
} from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { delay, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => {
	clearToasts()
	registerCooldown.clear()
})

const REGISTER = "/api/auth/register"
const SLOW_MS = 120

async function openRegister() {
	const user = userEvent.setup()
	const router = renderAt("/daftar")
	await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
	return { user, router }
}

async function reachBusiness() {
	const opened = await openRegister()
	await goToBusinessStep(opened.user)
	return opened
}

describe("kirim pendaftaran", { timeout: 20_000 }, () => {
	it("mengirim empat kolom sebagai JSON lalu membuka sambutan", async () => {
		const seen = recordBodies("post", REGISTER, () => createdResponse(FRESH_SESSION))
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		await expectWelcome(router)
		expect(seen.bodies).toEqual([
			{
				name: "Rani Lestari",
				email: REGISTER_VALUES.email,
				password: REGISTER_VALUES.password,
				businessName: "Kopi Senja",
			},
		])
		expect(seen.headers[0]?.get("content-type")).toContain("application/json")
	})

	it("memangkas spasi di nama, email, dan nama usaha", async () => {
		const seen = recordBodies("post", REGISTER, () => createdResponse(FRESH_SESSION))
		const { user, router } = await openRegister()
		await goToBusinessStep(user, {
			name: "  Rani  ",
			email: "  rani@kopisenja.id ",
			password: REGISTER_VALUES.password,
		})
		await submitBusiness(user, "  Kopi Senja  ")
		await expectWelcome(router)
		expect(seen.bodies[0]).toMatchObject({
			name: "Rani",
			email: "rani@kopisenja.id",
			businessName: "Kopi Senja",
		})
	})

	it("kembali ke langkah akun dan menandai email saat server menjawab 409 EMAIL_TAKEN", async () => {
		mockFieldErrors("post", REGISTER, 409, "CONFLICT", [
			{ location: "body.email", code: "EMAIL_TAKEN" },
		])
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		expect(await screen.findByText("Email ini sudah terdaftar. Coba masuk.")).toBeVisible()
		await waitFor(() => expect(screen.getByRole("textbox", { name: "Email" })).toHaveFocus())
		expect(screen.getByRole("heading", { level: 1, name: "Buat akun PANDU" })).toBeVisible()
		expect(router.state.location.pathname).toBe("/daftar")
	})

	it("menandai beberapa kolom akun dari galat 422 dan memfokuskan yang pertama", async () => {
		mockFieldErrors("post", REGISTER, 422, "VALIDATION_FAILED", [
			{ location: "body.password", code: "PASSWORD_TOO_SHORT" },
			{ location: "body.name", code: "NAME_TOO_SHORT" },
		])
		const { user } = await reachBusiness()
		await submitBusiness(user)
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeVisible()
		expect(screen.getByText("Nama minimal 2 huruf.")).toBeVisible()
		await waitFor(() => expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveFocus())
	})

	it("menandai nama usaha dari galat 422 dan tetap di langkah usaha", async () => {
		mockFieldErrors("post", REGISTER, 422, "VALIDATION_FAILED", [
			{ location: "body.businessName", code: "BUSINESS_NAME_INVALID" },
		])
		const { user } = await reachBusiness()
		await submitBusiness(user)
		expect(
			await screen.findByText("Nama usaha berisi karakter yang tidak bisa dipakai."),
		).toBeVisible()
		expect(screen.getByRole("textbox", { name: "Nama usaha" })).toHaveFocus()
	})

	it.each([
		[
			"jaringan putus",
			() => mockNetworkFailure("post", REGISTER),
			"Layanan sedang bermasalah, coba lagi sebentar.",
		],
		[
			"galat 500",
			() => mockServerError("post", REGISTER),
			"Layanan sedang bermasalah, coba lagi sebentar.",
		],
	])("menampilkan pesan umum untuk %s tanpa teks server", async (_label, arrange, message) => {
		arrange()
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		expect(await screen.findByRole("alert", { name: "" })).toHaveTextContent(message)
		expect(document.body.textContent).not.toContain("Rincian dari server.")
		expect(router.state.location.pathname).toBe("/daftar")
		expect(screen.getByRole("button", { name: "Buat akun" })).not.toHaveAttribute("data-pending")
	})

	it("tetap bisa mencoba lagi setelah jaringan putus", async () => {
		mockNetworkFailure("post", REGISTER)
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		await screen.findByRole("alert", { name: "" })
		apiServer.use(http.post(REGISTER, () => createdResponse(FRESH_SESSION)))
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		await expectWelcome(router)
	})

	it("mengirim satu permintaan walau tombol dan Enter ditekan berulang saat respons lambat", async () => {
		let calls = 0
		apiServer.use(
			http.post(REGISTER, async () => {
				calls += 1
				await delay(SLOW_MS)
				return createdResponse(FRESH_SESSION)
			}),
		)
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		await waitFor(() =>
			expect(screen.getByRole("button", { name: "Buat akun" })).toHaveAttribute(
				"data-pending",
				"true",
			),
		)
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		await user.keyboard("{Enter}")
		await expectWelcome(router)
		expect(calls).toBe(1)
	})

	it("mengunci tombol Buat akun dengan hitung mundur dari Retry-After tanpa teks server", async () => {
		mockRateLimit(REGISTER, 40)
		const { user, router } = await reachBusiness()
		await submitBusiness(user)
		expect(await screen.findByRole("alert", { name: "" })).toHaveTextContent(
			"Terlalu sering mencoba. Tombolnya aktif lagi sebentar lagi.",
		)
		const locked = screen.getByRole("button", { name: /^Coba lagi dalam \d+ detik$/ })
		expect(locked).toBeDisabled()
		expect(document.body.textContent).not.toContain("Rincian dari server.")
		expect(router.state.location.pathname).toBe("/daftar")
	})

	it("menawarkan Buat akun lagi setelah hitungan habis", async () => {
		mockRateLimit(REGISTER, 1)
		const { user } = await reachBusiness()
		await submitBusiness(user)
		await screen.findByRole("button", { name: /^Coba lagi dalam/ })
		expect(
			await screen.findByRole("button", { name: "Buat akun" }, { timeout: 4000 }),
		).toBeEnabled()
	})
})
