import { screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { goToBusinessStep, MAP_MOCK } from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { registerCooldown } from "@web/routes/_public/daftar/_stores/register-cooldown.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { act } from "react"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => registerCooldown.clear())

describe("useRegisterPage", { timeout: 20_000 }, () => {
	it("memulai dari langkah akun dengan status kosong", async () => {
		renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		expect(screen.getByRole("status")).toHaveTextContent("")
		expect(screen.queryByRole("textbox", { name: "Nama usaha" })).toBeNull()
	})

	it("mengumumkan langkah usaha dan menyembunyikan isian akun", async () => {
		const user = userEvent.setup()
		renderAt("/daftar")
		await goToBusinessStep(user)
		expect(screen.getByRole("status")).toHaveTextContent("Langkah 2 dari 2, nama usaha")
		expect(screen.queryByRole("textbox", { name: "Nama kamu" })).toBeNull()
	})

	it("membawa alamat tujuan ke tautan masuk", async () => {
		renderAt("/daftar?redirect=%2Fapp%2Fproduksi")
		const link = await screen.findByRole("link", { name: "Masuk" })
		expect(link).toHaveAttribute("href", "/masuk?redirect=%2Fapp%2Fproduksi")
	})

	it("membuang alamat tujuan jahat dari tautan masuk", async () => {
		renderAt("/daftar?redirect=javascript%3Aalert(1)")
		expect(await screen.findByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
	})

	it("menyembunyikan langkah yang tidak aktif dari pohon aksesibilitas", async () => {
		renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		const main = screen.getByRole("main")
		expect(within(main).queryByRole("button", { name: "Buat akun" })).toBeNull()
		expect(within(main).getByRole("button", { name: "Lanjut" })).toBeVisible()
	})

	it("menawarkan Buat akun biasa saat tidak ada hitungan, lalu mengunci dengan hitungan saat ada", async () => {
		const user = userEvent.setup()
		renderAt("/daftar")
		await goToBusinessStep(user)
		const button = screen.getByRole("button", { name: "Buat akun" })
		expect(button).toBeEnabled()
		act(() => registerCooldown.start(30))
		const locked = await screen.findByRole("button", { name: "Coba lagi dalam 30 detik" })
		expect(locked).toBeDisabled()
		act(() => registerCooldown.clear())
		expect(await screen.findByRole("button", { name: "Buat akun" })).toBeEnabled()
	})

	it("membersihkan hitungan saat halaman ditinggalkan", async () => {
		const router = renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		registerCooldown.start(30)
		await router.navigate({ to: "/masuk" })
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		expect(registerCooldown.store.get().remaining).toBe(0)
	})
})
