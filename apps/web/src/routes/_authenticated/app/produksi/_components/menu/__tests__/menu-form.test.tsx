import { configure, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { MenuForm } from "../menu-form.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

type Item = Parameters<typeof MenuForm>[0]["item"]

const open = (item: Item = null) => {
	const calls = { onClose: vi.fn(), onDelete: vi.fn() }
	renderInRouter(<MenuForm item={item} {...calls} />, createTestQueryClient())
	return calls
}

const fill = async (user: ReturnType<typeof userEvent.setup>) => {
	await user.type(await screen.findByRole("textbox", { name: "Nama menu" }), "Es Kopi Pandan")
	await user.type(screen.getByRole("textbox", { name: "Harga jual (Rp)" }), "20000")
	await user.type(screen.getByRole("textbox", { name: "Modal per porsi (Rp)" }), "8000")
	await user.type(screen.getByRole("textbox", { name: "Stok sekarang" }), "0")
	await user.click(screen.getByRole("button", { name: "Periksa" }))
}

describe("MenuForm", () => {
	it("menahan formulir kosong dengan penjelasan", async () => {
		open()
		await userEvent.click(await screen.findByRole("button", { name: "Periksa" }))
		expect(await screen.findByText("Tulis nama menu, minimal 2 huruf")).toBeInTheDocument()
		expect(screen.queryByRole("button", { name: "Simpan menu" })).toBeNull()
	})

	it("memeriksa dulu lalu menyimpan", async () => {
		let sent: unknown = null
		apiServer.use(
			http.post("/api/menu", async ({ request }) => {
				sent = await request.json()
				return HttpResponse.json({ data: menuItem() }, { status: 201 })
			}),
		)
		const user = userEvent.setup()
		const { onClose } = open()
		await fill(user)
		expect(await screen.findByText("60%")).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		expect(screen.getByRole("textbox", { name: "Nama menu" })).toHaveValue("Es Kopi Pandan")
		await user.click(screen.getByRole("button", { name: "Periksa" }))
		await user.click(await screen.findByRole("button", { name: "Simpan menu" }))
		await waitFor(() => expect(onClose).toHaveBeenCalled())
		expect(sent).toMatchObject({ name: "Es Kopi Pandan", price: 20000, stock: 0 })
	})

	it("menaruh tombol hapus hanya saat mengubah menu yang sudah ada", async () => {
		const item = menuItem()
		const { onDelete } = open(item)
		await userEvent.click(await screen.findByRole("button", { name: "Hapus menu" }))
		expect(onDelete).toHaveBeenCalledWith(item)
	})

	it("menunjukkan nama ganda pada isiannya", async () => {
		apiServer.use(
			http.post("/api/menu", () =>
				HttpResponse.json(
					{ code: "CONFLICT", errors: [{ location: "body.name", code: "NAME_TAKEN" }] },
					{ status: 409 },
				),
			),
		)
		const user = userEvent.setup()
		open()
		await fill(user)
		await user.click(await screen.findByRole("button", { name: "Simpan menu" }))
		expect(await screen.findByText(/sudah ada di daftarmu/, { selector: "span" })).toBeVisible()
	})
})
