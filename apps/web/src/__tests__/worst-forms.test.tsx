import { configure, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { DeleteForm } from "@web/routes/_authenticated/app/pengaturan/_components/delete-form.tsx"
import { ProfileForm } from "@web/routes/_authenticated/app/pengaturan/_components/profile-form.tsx"
import { MenuForm } from "@web/routes/_authenticated/app/produksi/_components/menu/menu-form.tsx"
import { SaleForm } from "@web/routes/_authenticated/app/produksi/_components/sales/sale-form.tsx"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { delay, HttpResponse, http } from "msw"
import type { ReactElement } from "react"
import { describe, expect, it, vi } from "vitest"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

function countSlow(method: "post" | "put" | "delete", path: string) {
	const calls = { count: 0 }
	apiServer.use(
		http[method](path, async () => {
			calls.count += 1
			await delay(400)
			return HttpResponse.error()
		}),
	)
	return calls
}

async function pressTwice(node: ReactElement, button: string, fill: () => Promise<void>) {
	const user = userEvent.setup()
	renderInRouter(node, createTestQueryClient())
	await screen.findByRole("button", { name: button }, { timeout: 10_000 })
	await fill()
	await user.click(screen.getByRole("button", { name: button }))
	await user.click(screen.getByRole("button", { name: new RegExp(button) }))
	await user.keyboard("{Enter}")
}

describe("formulir saat respons lambat", () => {
	it("penjualan: tombol dan Enter berulang tetap satu permintaan", async () => {
		const calls = countSlow("post", "/api/sales")
		const user = userEvent.setup()
		await pressTwice(
			<SaleForm menu={[menuItem()]} onClose={vi.fn()} />,
			"Simpan penjualan",
			async () => {
				await user.click(screen.getByRole("button", { name: /Pilih menu/ }))
				await user.click(screen.getByRole("option", { name: "Es Kopi Susu" }))
				await user.type(screen.getByRole("textbox", { name: "Jumlah terjual" }), "3")
			},
		)
		await waitFor(() => expect(calls.count).toBe(1))
		await delay(500)
		expect(calls.count).toBe(1)
	})

	it("profil usaha: tombol dan Enter berulang tetap satu permintaan", async () => {
		const calls = countSlow("put", "/api/business")
		const user = userEvent.setup()
		await pressTwice(<ProfileForm business={SAVED_BUSINESS} />, "Simpan nama", async () => {
			await user.type(screen.getByRole("textbox"), " Baru")
		})
		await waitFor(() => expect(calls.count).toBe(1))
		await delay(500)
		expect(calls.count).toBe(1)
	})

	it("hapus usaha: tombol dan Enter berulang tetap satu permintaan", async () => {
		const calls = countSlow("delete", "/api/business")
		const user = userEvent.setup()
		await pressTwice(<DeleteForm businessName="Kopi Senja" />, "Hapus usaha", async () => {
			await user.type(screen.getByRole("textbox"), "Kopi Senja")
		})
		await waitFor(() => expect(calls.count).toBe(1))
		await delay(500)
		expect(calls.count).toBe(1)
	})
})

describe("ubah menu tanpa perubahan", () => {
	it("mengunci tombol Periksa sampai ada yang benar-benar berubah", async () => {
		const user = userEvent.setup()
		renderInRouter(
			<MenuForm item={menuItem()} onClose={vi.fn()} onDelete={vi.fn()} />,
			createTestQueryClient(),
		)
		const review = await screen.findByRole("button", { name: "Periksa" })
		const name = screen.getByRole("textbox", { name: "Nama menu" })
		expect(review).toBeDisabled()
		await user.type(name, "  {Enter}")
		expect(screen.queryByRole("button", { name: "Simpan menu" })).toBeNull()
		await user.type(name, "Aren")
		expect(review).toBeEnabled()
	})
})
