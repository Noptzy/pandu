import { configure, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { MenuDeleteDialog } from "../menu-delete-dialog.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

describe("MenuDeleteDialog", () => {
	it("tidak menghapus saat dibatalkan, menghapus setelah dikonfirmasi", async () => {
		let deleted = 0
		apiServer.use(
			http.delete("/api/menu/:id", () => {
				deleted += 1
				return new HttpResponse(null, { status: 204 })
			}),
		)
		const onClose = vi.fn()
		renderInRouter(
			<MenuDeleteDialog item={menuItem()} onClose={onClose} />,
			createTestQueryClient(),
		)
		await userEvent.click(await screen.findByRole("button", { name: "Batal" }))
		expect(deleted).toBe(0)
		await userEvent.click(screen.getByRole("button", { name: "Hapus menu" }))
		await waitFor(() => expect(deleted).toBe(1))
		expect(onClose).toHaveBeenCalledTimes(2)
	})
})
