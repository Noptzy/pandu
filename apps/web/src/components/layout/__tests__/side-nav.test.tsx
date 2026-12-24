import { screen, within } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import type { ComponentProps } from "react"
import { describe, expect, it } from "vitest"
import { NAV_ITEMS } from "../nav-items.ts"
import { SideNav } from "../side-nav.tsx"

setupApiServer()

async function show(changes: Partial<ComponentProps<typeof SideNav>>) {
	await renderPart(
		<SideNav items={NAV_ITEMS} activeKey="chat" pendingApprovals={0} {...changes} />,
		"Produksi",
	)
	return within(screen.getByRole("navigation", { name: "Menu dashboard" }))
}

describe("SideNav", { timeout: 20_000 }, () => {
	it("menandai tepat satu halaman", async () => {
		const nav = await show({ activeKey: "peta" })
		const current = nav.getAllByRole("link").filter((link) => link.hasAttribute("aria-current"))
		expect(current.map((link) => link.textContent)).toEqual(["Peta"])
	})

	it("menyebut jumlah izin yang menunggu hanya di Chat", async () => {
		const nav = await show({ pendingApprovals: 3 })
		expect(nav.getByRole("link", { name: /Chat.*3 menunggu izin/ })).toBeVisible()
		expect(nav.getAllByText(/menunggu izin/)).toHaveLength(1)
	})

	it("tanpa lencana saat tidak ada yang menunggu", async () => {
		const nav = await show({})
		expect(nav.queryByText(/menunggu izin/)).toBeNull()
	})
})
