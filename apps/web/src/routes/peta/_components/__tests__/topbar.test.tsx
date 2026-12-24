import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { Topbar } from "../topbar.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

afterEach(() => {
	document.documentElement.classList.remove("dark")
})

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	localStorage.clear()
})

afterEach(() => document.documentElement.classList.remove("dark"))

async function setup() {
	const { wrapper: Wrapper } = createPetaWrapper()
	renderInRouter(
		<Wrapper>
			<Topbar />
		</Wrapper>,
	)
	await screen.findByRole("banner")
	return userEvent.setup()
}

describe("Topbar", () => {
	it("menampilkan judul halaman", async () => {
		await setup()
		expect(
			screen.getByRole("heading", { level: 1, name: "Peta F&B Kota Bandung" }),
		).toBeInTheDocument()
	})

	it("menautkan logo ke beranda dan menyediakan ajakan daftar gratis", async () => {
		await setup()
		expect(screen.getByRole("link", { name: "PANDU, kembali ke beranda" })).toHaveAttribute(
			"href",
			"/",
		)
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
	})

	it("menyediakan tiga mode dengan kedai kopi terpilih sejak awal", async () => {
		await setup()
		const group = screen.getByRole("radiogroup", { name: "Warnai kecamatan berdasarkan" })
		expect(group).toBeVisible()
		expect(
			screen.getAllByRole("radio").map((radio) => radio.closest("label")?.textContent),
		).toEqual(["Skor kedai kopi", "Skor warung makan", "Kepadatan F&B"])
		expect(screen.getByRole("radio", { name: "Skor kedai kopi" })).toBeChecked()
	})

	it("mengganti mode dengan klik dan menaruhnya di alamat", async () => {
		const user = await setup()
		await user.click(screen.getByText("Skor warung makan"))
		expect(routeApiState.navigate.mock.calls.at(-1)?.[0].search({})).toEqual({ mode: "makan" })
	})

	it("mengganti mode dengan panah papan ketik", async () => {
		const user = await setup()
		await user.click(screen.getByText("Skor kedai kopi"))
		routeApiState.navigate.mockClear()
		await user.keyboard("{ArrowRight}")
		expect(routeApiState.navigate.mock.calls.at(-1)?.[0].search({})).toEqual({ mode: "makan" })
	})

	it("mengikuti mode dari alamat", async () => {
		resetRouteApi({ mode: "sebaran" })
		await setup()
		expect(screen.getByRole("radio", { name: "Kepadatan F&B" })).toBeChecked()
	})

	it("membuka laci Cara menilai", async () => {
		const user = await setup()
		await user.click(screen.getByRole("button", { name: "Cara menilai" }))
		expect(mapStore.get().methodOpen).toBe(true)
	})

	it("menyediakan tombol tema yang berganti antara terang dan gelap", async () => {
		const user = await setup()
		await user.click(screen.getByRole("button", { name: "Ganti ke mode gelap" }))
		expect(document.documentElement).toHaveClass("dark")
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeVisible()
	})

	it("tetap lengkap dalam mode gelap", async () => {
		document.documentElement.classList.add("dark")
		await setup()
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toBeVisible()
		expect(screen.getByRole("navigation", { name: "Akun dan bantuan" })).toBeVisible()
	})

	it("memuat logo dekoratif untuk terang dan gelap tanpa teks pengganti", async () => {
		await setup()
		const logos = screen
			.getByRole("link", { name: "PANDU, kembali ke beranda" })
			.querySelectorAll("img")
		expect(logos).toHaveLength(2)
		for (const logo of logos) expect(logo).toHaveAttribute("alt", "")
	})

	it("memperluas area sentuh Daftar gratis hingga 44 px di HP tanpa mengubah tampilannya", async () => {
		await setup()
		const cta = screen.getByRole("link", { name: "Daftar gratis" })
		expect(cta).toHaveClass("max-[900px]:h-[34px]", "pointer-coarse:before:-inset-y-[5px]")
	})
})
