import { act, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import {
	ACCOUNT_PROMPT,
	accountPromptActions,
	accountPromptStore,
} from "@web/routes/peta/_stores/account-prompt-store.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { beforeEach, describe, expect, it } from "vitest"
import { AccountPromptDialog } from "../account-prompt-dialog.tsx"

beforeEach(() => accountPromptActions.close())

async function open(kind: "save" | "compare") {
	renderInRouter(<AccountPromptDialog />)
	await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
	act(() => accountPromptActions.open(kind))
	return await screen.findByRole("dialog")
}

describe("AccountPromptDialog", () => {
	it("tidak tampil bila belum diminta", async () => {
		renderInRouter(<AccountPromptDialog />)
		await act(async () => undefined)
		expect(screen.queryByRole("dialog")).toBeNull()
		expect(accountPromptStore.get().kind).toBeNull()
	})

	it("mengajak masuk atau daftar saat menyimpan incaran, dengan bahasa ramah", async () => {
		const dialog = await open(ACCOUNT_PROMPT.save)
		expect(dialog).toHaveAccessibleName("Menyimpan incaran butuh akun gratis")
		expect(dialog).toHaveTextContent(
			"Cukup email dan kata sandi. Tanpa kartu, tanpa paket berbayar.",
		)
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
	})

	it("menyebut perbandingan saat menyimpan perbandingan", async () => {
		const dialog = await open(ACCOUNT_PROMPT.compare)
		expect(dialog).toHaveAccessibleName("Menyimpan perbandingan butuh akun gratis")
	})

	it("menutup dengan Esc dan mengosongkan store", async () => {
		await open(ACCOUNT_PROMPT.save)
		await userEvent.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		expect(accountPromptStore.get().kind).toBeNull()
	})

	it("menutup lewat tombol Tutup", async () => {
		await open(ACCOUNT_PROMPT.save)
		await userEvent.click(screen.getByRole("button", { name: "Tutup" }))
		await waitFor(() => expect(accountPromptStore.get().kind).toBeNull())
	})

	it("mengosongkan store saat memilih Masuk agar tidak muncul lagi saat kembali", async () => {
		await open(ACCOUNT_PROMPT.save)
		await userEvent.click(screen.getByRole("link", { name: "Masuk" }))
		expect(accountPromptStore.get().kind).toBeNull()
	})

	it("memindahkan fokus ke dalam dialog saat terbuka", async () => {
		const dialog = await open(ACCOUNT_PROMPT.save)
		await waitFor(() => expect(dialog.contains(document.activeElement)).toBe(true))
	})
})
