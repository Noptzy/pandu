import { act, render, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { AppToasts } from "../app-toasts.tsx"
import { Dialog } from "../dialog.tsx"
import { Icon } from "../icon.tsx"
import { clearToasts, MAX_TOASTS, pushToast, TOAST_AUTO_CLOSE_MS } from "../toast-store.ts"

beforeEach(() => {
	clearToasts()
})

afterEach(() => {
	clearToasts()
	vi.useRealTimers()
})

describe("AppToasts", () => {
	it("tidak menampilkan apa pun selama antrean kosong", () => {
		render(<AppToasts />)
		expect(screen.queryByRole("status")).not.toBeInTheDocument()
		expect(screen.queryByRole("alert")).not.toBeInTheDocument()
	})

	it("memakai ikon centang, info, dan seru untuk tiap jenis", () => {
		render(<AppToasts />)
		act(() => {
			pushToast({ kind: "success", title: "Tersimpan" })
			pushToast({ kind: "info", title: "Maksimal 3 kecamatan" })
			pushToast({ kind: "danger", title: "Gagal menyimpan" })
		})
		const [success, info] = screen.getAllByRole("status")
		const danger = screen.getByRole("alert")
		expect(success?.querySelector("[data-icon='ok']")).not.toBeNull()
		expect(info?.querySelector("[data-icon='info']")).not.toBeNull()
		expect(danger.querySelector("[data-icon='alert']")).not.toBeNull()
	})

	it("memberi tombol tutup dengan ikon silang dan nama yang jelas", () => {
		render(<AppToasts />)
		act(() => {
			pushToast({ kind: "info", title: "Halo" })
		})
		const close = screen.getByRole("button", { name: "Tutup pemberitahuan" })
		expect(close.querySelector("[data-icon='x']")).not.toBeNull()
	})

	it("menutup toast lewat tombol tutup", async () => {
		const user = userEvent.setup()
		render(<AppToasts />)
		act(() => {
			pushToast({ kind: "danger", title: "Gagal" })
		})
		await user.click(screen.getByRole("button", { name: "Tutup pemberitahuan" }))
		await vi.waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument())
	})

	it("menampilkan judul panjang tanpa potongan dan teks rincian bila ada", () => {
		render(<AppToasts />)
		const title = "Rencana produksi ".repeat(20).trim()
		act(() => {
			pushToast({ kind: "success", title, text: "Tersimpan untuk Jumat" })
		})
		const toast = screen.getByRole("status")
		expect(within(toast).getByText(title)).toBeInTheDocument()
		expect(within(toast).getByText("Tersimpan untuk Jumat")).toBeInTheDocument()
	})

	it("hanya menampilkan tiga toast terbaru", () => {
		render(<AppToasts />)
		act(() => {
			for (let index = 0; index < MAX_TOASTS + 4; index += 1) {
				pushToast({ kind: "danger", title: `Galat ${index}` })
			}
		})
		expect(screen.getAllByRole("alert")).toHaveLength(MAX_TOASTS)
		expect(screen.queryByText("Galat 0")).not.toBeInTheDocument()
		expect(screen.getByText(`Galat ${MAX_TOASTS + 3}`)).toBeInTheDocument()
	})

	it("menyimpan toast danger sampai ditutup dan menghapus toast lain otomatis", () => {
		vi.useFakeTimers()
		render(<AppToasts />)
		act(() => {
			pushToast({ kind: "danger", title: "Gagal" })
			pushToast({ kind: "success", title: "Berhasil" })
		})
		act(() => {
			vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS * 2)
		})
		expect(screen.getByRole("alert")).toBeInTheDocument()
		expect(screen.queryByRole("status")).not.toBeInTheDocument()
	})

	it("tetap bisa ditutup dengan penunjuk saat dialog terbuka dan tidak menutup dialog", async () => {
		const user = userEvent.setup()
		render(
			<>
				<AppToasts />
				<Dialog isOpen title="Hapus incaran" closeIcon={<Icon name="x" />}>
					Isi dialog
				</Dialog>
			</>,
		)
		await screen.findByRole("dialog")
		act(() => {
			pushToast({ kind: "danger", title: "Gagal menyimpan" })
		})

		expect(screen.getByRole("alert")).toHaveTextContent("Gagal menyimpan")
		await user.click(screen.getByRole("button", { name: "Tutup pemberitahuan" }))

		await vi.waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument())
		expect(screen.getByRole("dialog")).toBeInTheDocument()
	})
})
