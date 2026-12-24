import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { MenuList } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-list.ts"
import { describe, expect, it, vi } from "vitest"
import { MenuContent } from "../menu-content.tsx"

const list = (changes: Partial<MenuList>): MenuList => ({
	status: "empty",
	rows: [],
	pager: null,
	isFiltered: false,
	failure: { text: "Koneksi terputus", helpCode: null },
	isRetrying: false,
	retry: vi.fn(),
	...changes,
})

const dialogs = () => ({
	dialog: null,
	add: vi.fn(),
	edit: vi.fn(),
	remove: vi.fn(),
	close: vi.fn(),
})

const show = (model: MenuList, actions = dialogs(), onClear = vi.fn()) =>
	render(<MenuContent list={model} dialogs={actions} onClear={onClear} />)

describe("MenuContent", () => {
	it("memuat", () => {
		show(list({ status: "loading" }))
		expect(screen.getByRole("status")).toHaveTextContent("Memuat daftar menu")
	})

	it("gagal dengan coba lagi", async () => {
		const retry = vi.fn()
		show(list({ status: "failed", retry }))
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(retry).toHaveBeenCalledOnce()
	})

	it("kosong karena filter", async () => {
		const onClear = vi.fn()
		show(list({ isFiltered: true }), dialogs(), onClear)
		await userEvent.click(screen.getByRole("button", { name: "Hapus filter" }))
		expect(onClear).toHaveBeenCalledOnce()
	})

	it("belum punya menu", async () => {
		const actions = dialogs()
		show(list({}), actions)
		await userEvent.click(screen.getByRole("button", { name: "Tambah menu" }))
		expect(actions.add).toHaveBeenCalledOnce()
	})

	it("menampilkan tabel", () => {
		show(list({ status: "ready" }))
		expect(screen.getByRole("table", { name: "Daftar menu" })).toBeInTheDocument()
	})
})
