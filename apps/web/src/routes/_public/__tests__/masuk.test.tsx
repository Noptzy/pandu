import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { ART_LABEL, LOGIN_ART } from "@web/components/features/auth/art-copy.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it, vi } from "vitest"
import { fillLoginEmail, MAP_MOCK, passwordBox } from "./auth-page-helpers.ts"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => {
	document.documentElement.classList.remove("dark")
})

describe("rute /masuk", { timeout: 20_000 }, () => {
	it("menaruh formulir satu langkah di samping peta skor", async () => {
		renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		expect(screen.getByRole("textbox", { name: "Email" })).toBeVisible()
		expect(passwordBox()).toBeVisible()
		const art = screen.getByRole("complementary", { name: ART_LABEL })
		expect(art).toHaveTextContent(LOGIN_ART.title)
		await waitFor(() => expect(within(art).getAllByRole("listitem")).toHaveLength(3))
	})

	it("tetap bisa dipakai saat data skor gagal dimuat", async () => {
		mockServerError("get", "/api/areas")
		renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		expect(screen.getByRole("button", { name: "Masuk" })).toBeEnabled()
	})

	it("menautkan logo, lupa kata sandi, dan daftar", async () => {
		renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		const href = (name: string) => screen.getByRole("link", { name }).getAttribute("href")
		expect(href("PANDU, ke halaman depan")).toBe("/")
		expect(href("Lupa kata sandi?")).toBe("/lupa-kata-sandi")
		expect(href("Daftar gratis")).toBe("/daftar")
	})

	it("memuat logo terang dan gelap serta mengganti mode lewat tombol tema", async () => {
		const user = userEvent.setup()
		renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		const logos = [...document.querySelectorAll("img[src^='/logo-mark']")]
		expect(logos.map((logo) => logo.getAttribute("src"))).toEqual([
			"/logo-mark.png",
			"/logo-mark-gelap.png",
		])
		expect(logos[0]).toHaveClass("dark:hidden")
		expect(logos[1]).toHaveClass("hidden", "dark:block")
		await user.click(screen.getByRole("button", { name: "Ganti ke mode gelap" }))
		expect(document.documentElement).toHaveClass("dark")
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeInTheDocument()
	})

	it("tetap berfungsi penuh di mode gelap", async () => {
		document.documentElement.classList.add("dark")
		const user = userEvent.setup()
		renderAt("/masuk")
		await fillLoginEmail(user)
		expect(screen.getByRole("button", { name: "Masuk" })).toBeVisible()
	})

	it("mengosongkan isian saat halaman dibuka lagi", async () => {
		const user = userEvent.setup()
		const router = renderAt("/masuk")
		await fillLoginEmail(user)
		await router.navigate({ to: "/daftar" })
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		await router.navigate({ to: "/masuk" })
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveValue("")
	})
})
