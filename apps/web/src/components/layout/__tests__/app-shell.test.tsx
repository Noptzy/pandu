import { screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { AppShell, type AppShellProps } from "../app-shell.tsx"
import { renderAtPath, stubViewport } from "./render-at-path.tsx"

function renderShell(url: string, overrides: Partial<AppShellProps> = {}) {
	const onLogout = vi.fn()
	const router = renderAtPath(
		<AppShell
			businessName="Kopi Senja"
			district="Coblong"
			pendingApprovals={0}
			onLogout={onLogout}
			{...overrides}
		>
			<h1>Isi halaman</h1>
		</AppShell>,
		url,
	)
	return { onLogout, router }
}

async function menu() {
	return within(await screen.findByRole("navigation", { name: "Menu dashboard" }))
}

describe("AppShell", () => {
	beforeEach(() => {
		localStorage.clear()
		document.documentElement.classList.remove("dark")
		stubViewport(1440)
	})

	afterEach(() => {
		vi.unstubAllGlobals()
		vi.restoreAllMocks()
	})

	it("shows the page inside the main area", async () => {
		renderShell("/app/ringkasan")
		const main = await screen.findByRole("main")
		expect(within(main).getByRole("heading", { name: "Isi halaman" })).toBeInTheDocument()
	})

	it("marks the shell so the bright dashboard theme applies", async () => {
		renderShell("/app/ringkasan")
		const main = await screen.findByRole("main")
		expect(main.closest("[data-dashboard]")).not.toBeNull()
	})

	it.each([
		["/app/ringkasan", "Ringkasan"],
		["/app/peta", "Peta"],
		["/app/produksi", "Produksi"],
		["/app/chat", "Chat"],
	])("lights up %s in the menu", async (url, label) => {
		renderShell(url)
		const nav = await menu()
		const current = nav.getAllByRole("link").filter((link) => link.hasAttribute("aria-current"))
		expect(current).toHaveLength(1)
		expect(current[0]).toHaveTextContent(label)
	})

	it.each(["/app/pengaturan", "/app/entah"])("lights up nothing on %s", async (url) => {
		renderShell(url)
		const nav = await menu()
		for (const link of nav.getAllByRole("link")) expect(link).not.toHaveAttribute("aria-current")
	})

	it("starts the menu with the chat", async () => {
		renderShell("/app/chat")
		const nav = await menu()
		expect(nav.getAllByRole("link").map((link) => link.textContent)).toEqual([
			"Chat",
			"Ringkasan",
			"Peta",
			"Produksi",
		])
	})

	it("hides the badge at zero and shows the number from props", async () => {
		renderShell("/app/ringkasan", { pendingApprovals: 0 })
		await menu()
		expect(screen.queryByText(/menunggu izin/)).toBeNull()
	})

	it("shows the number of waiting approvals", async () => {
		renderShell("/app/ringkasan", { pendingApprovals: 4 })
		expect(await screen.findByRole("link", { name: "Chat, 4 menunggu izin" })).toBeVisible()
	})

	it("shows a skeleton while the business name is unknown", async () => {
		renderShell("/app/ringkasan", { businessName: null })
		const trigger = await screen.findByRole("button", { name: "Menu usaha" })
		expect(trigger.querySelector("[data-skeleton]")).not.toBeNull()
	})

	it("shows the business name and its district", async () => {
		renderShell("/app/ringkasan")
		const trigger = await screen.findByRole("button", { name: "Menu usaha Kopi Senja" })
		expect(trigger).toHaveTextContent("Kopi SenjaCoblong")
	})

	it("has the theme toggle next to the business menu", async () => {
		renderShell("/app/ringkasan")
		expect(await screen.findByRole("button", { name: "Ganti ke mode gelap" })).toBeInTheDocument()
	})

	it("opens settings and logs out from the business menu", async () => {
		const user = userEvent.setup()
		const { onLogout, router } = renderShell("/app/ringkasan")
		const trigger = await screen.findByRole("button", { name: /Menu usaha/ })
		await user.click(trigger)
		await user.click(await screen.findByRole("menuitem", { name: "Keluar" }))
		expect(onLogout).toHaveBeenCalledTimes(1)
		await user.click(trigger)
		await user.click(await screen.findByRole("menuitem", { name: "Pengaturan" }))
		await vi.waitFor(() => expect(router.state.location.pathname).toBe("/app/pengaturan"))
	})

	it("blocks a second logout while the first is running", async () => {
		const user = userEvent.setup()
		const { onLogout } = renderShell("/app/ringkasan", { isLoggingOut: true })
		await user.click(await screen.findByRole("button", { name: /Menu usaha/ }))
		await user.click(await screen.findByRole("menuitem", { name: "Keluar" }))
		expect(onLogout).not.toHaveBeenCalled()
	})

	it("renders one menu on a 375 px phone", async () => {
		stubViewport(375)
		renderShell("/app/ringkasan")
		await menu()
		expect(screen.getAllByRole("navigation")).toHaveLength(1)
	})

	it("opens another page from the menu", async () => {
		const user = userEvent.setup()
		const { router } = renderShell("/app/ringkasan")
		await user.click((await menu()).getByRole("link", { name: "Produksi" }))
		expect(router.state.location.pathname).toBe("/app/produksi")
	})
})
