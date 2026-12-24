import { configure, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useMenuDialogs } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-dialogs.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { MenuTab } from "../menu-tab.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => resetSearch({ tab: "menu" }))

function Page() {
	return <MenuTab page={{ menu: useMenuDialogs() }} />
}

describe("MenuTab", () => {
	it("menyaring lewat alamat dan membuka dialog ubah serta hapus", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([menuItem()]))))
		const user = userEvent.setup()
		renderInRouter(<Page />, createTestQueryClient())
		await user.click(await screen.findByRole("radio", { name: "Minuman" }))
		expect(searchNow()).toEqual({ tab: "menu", kategori: "minuman" })
		await user.click(await screen.findByRole("button", { name: "Ubah Es Kopi Susu" }))
		expect(screen.getByRole("dialog", { name: "Ubah Es Kopi Susu" })).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: "Hapus menu" }))
		expect(await screen.findByRole("dialog", { name: "Hapus Es Kopi Susu?" })).toBeInTheDocument()
	})
})
