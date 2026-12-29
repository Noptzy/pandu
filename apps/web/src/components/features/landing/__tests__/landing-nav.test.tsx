import { act, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { LandingNav } from "../landing-nav.tsx"

const root = document.documentElement

beforeEach(() => {
	localStorage.clear()
	root.classList.remove("dark")
})

afterEach(() => {
	Object.defineProperty(window, "scrollY", { configurable: true, value: 0 })
})

describe("LandingNav", () => {
	it("menautkan merek ke beranda dengan nama yang jelas", async () => {
		renderInRouter(<LandingNav />)
		const brand = await screen.findByRole("link", { name: "PANDU, halaman depan" })
		expect(brand).toHaveAttribute("href", "/")
		expect(within(brand).getByText("PANDU")).toBeInTheDocument()
	})

	it("memasang dua logo, satu untuk tiap mode", async () => {
		renderInRouter(<LandingNav />)
		await screen.findByRole("banner")
		const logos = [...document.body.querySelectorAll("img")]
		expect(logos.map((logo) => logo.getAttribute("src"))).toEqual([
			"/logo-mark.png",
			"/logo-mark-gelap.png",
		])
		for (const logo of logos) expect(logo).toHaveAttribute("alt", "")
		expect(logos[0]).toHaveClass("dark:hidden")
		expect(logos[1]).toHaveClass("hidden", "dark:block")
	})

	it("memuat tiga tautan bagian halaman di navigasi utama", async () => {
		renderInRouter(<LandingNav />)
		const nav = await screen.findByRole("navigation", { name: "Utama" })
		const links = within(nav).getAllByRole("link")
		expect(links.map((link) => [link.textContent, link.getAttribute("href")])).toEqual([
			["Cara menilai", "/#skor"],
			["Produksi", "/#produksi"],
			["Data dan pertanyaan", "/#data"],
		])
	})

	it("menyediakan tombol masuk dan buka peta", async () => {
		renderInRouter(<LandingNav />)
		expect(await screen.findByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
		expect(screen.getByRole("link", { name: "Buka peta" })).toHaveAttribute("href", "/peta")
	})

	it("menyembunyikan tautan bagian di layar sempit, Masuk tetap ada", async () => {
		renderInRouter(<LandingNav />)
		const nav = await screen.findByRole("navigation", { name: "Utama" })
		expect(nav).toHaveClass("max-[1000px]:hidden")
		expect(screen.getByRole("link", { name: "Masuk" }).className).not.toContain("hidden")
	})

	it("memuat satu tombol ganti tema yang mengganti mode dalam sekali klik", async () => {
		const user = userEvent.setup()
		renderInRouter(<LandingNav />)
		await user.click(await screen.findByRole("button", { name: "Ganti ke mode gelap" }))
		expect(root.classList.contains("dark")).toBe(true)
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeInTheDocument()
	})

	it("memudarkan halaman dan memberi bayangan pada kapsul setelah tergulir", async () => {
		renderInRouter(<LandingNav />)
		const header = await screen.findByRole("banner")
		expect(header).toHaveAttribute("data-scrolled", "false")
		Object.defineProperty(window, "scrollY", { configurable: true, value: 80 })
		act(() => {
			window.dispatchEvent(new Event("scroll"))
		})
		expect(header).toHaveAttribute("data-scrolled", "true")
		expect(header.previousElementSibling).toHaveAttribute("data-scrolled", "true")
		expect(screen.getByRole("navigation", { name: "Utama" })).toHaveClass(
			"group-data-[scrolled=true]:shadow-lg",
		)
	})

	it("dapat dijangkau dengan papan ketik sesuai urutan baca", async () => {
		const user = userEvent.setup()
		renderInRouter(<LandingNav />)
		await screen.findByRole("banner")
		await user.tab()
		expect(screen.getByRole("link", { name: "PANDU, halaman depan" })).toHaveFocus()
		await user.tab()
		expect(screen.getByRole("link", { name: "Cara menilai" })).toHaveFocus()
	})
})
