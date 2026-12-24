import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import {
	createdResponse,
	fillAccount,
	goToBusinessStep,
	MAP_MOCK,
	passwordBox,
	REGISTER_VALUES,
} from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { recordBodies } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => clearToasts())

const REGISTER = "/api/auth/register"

async function openRegister() {
	const user = userEvent.setup()
	const router = renderAt("/daftar")
	await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
	return { user, router }
}

async function reachBusiness() {
	const opened = await openRegister()
	await goToBusinessStep(opened.user)
	return opened
}

describe("langkah akun", { timeout: 20_000 }, () => {
	it("menandai tiga kolom kosong, memberi ringkasan, dan memfokuskan kolom nama", async () => {
		const { user } = await openRegister()
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(await screen.findByText("Tulis namamu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Tulis emailmu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Tulis kata sandimu dulu.")).toBeInTheDocument()
		expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveFocus()
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Periksa 3 isian"])
		expect(screen.queryByRole("textbox", { name: "Nama usaha" })).toBeNull()
	})

	it("memperlakukan Enter sebagai Lanjut dan tidak mengirim ke server", async () => {
		const seen = recordBodies("post", REGISTER, () => createdResponse(FRESH_SESSION))
		const { user } = await openRegister()
		await fillAccount(user)
		await user.keyboard("{Enter}")
		expect(await screen.findByRole("textbox", { name: "Nama usaha" })).toBeVisible()
		expect(screen.getByRole("heading", { level: 1, name: "Apa nama usahamu?" })).toBeVisible()
		expect(seen.bodies).toEqual([])
	})

	it.each([
		["nama 1 huruf", { name: "R" }, "Nama minimal 2 huruf."],
		[
			"nama 81 karakter",
			{ name: "r".repeat(81) },
			"Nama terlalu panjang, paling banyak 80 karakter.",
		],
		["email Unicode", { email: "räni@kopi.id" }, "Tulis email dengan format nama@domain.id"],
		["kata sandi 11 karakter", { password: "k".repeat(11) }, "Kata sandi minimal 12 karakter."],
		[
			"kata sandi 129 karakter",
			{ password: "k".repeat(129) },
			"Kata sandi terlalu panjang, paling banyak 128 karakter.",
		],
	])("menolak %s tanpa pindah langkah", async (_label, override, message) => {
		const { user } = await openRegister()
		await fillAccount(user, { ...REGISTER_VALUES, ...override })
		await user.keyboard("{Enter}")
		expect(await screen.findByText(message)).toBeInTheDocument()
		expect(screen.queryByRole("textbox", { name: "Nama usaha" })).toBeNull()
	})

	it("menerima kata sandi emoji 12 karakter", async () => {
		const { user } = await openRegister()
		await goToBusinessStep(user, { ...REGISTER_VALUES, password: "😀".repeat(12) })
		expect(screen.getByRole("textbox", { name: "Nama usaha" })).toBeVisible()
	})
})

describe("langkah usaha", () => {
	it("menolak kolom kosong dan persetujuan yang belum dicentang", async () => {
		const seen = recordBodies("post", REGISTER, () => createdResponse(FRESH_SESSION))
		const { user } = await reachBusiness()
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(await screen.findByText("Tulis nama usahamu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Centang persetujuan dulu untuk membuat akun")).toBeInTheDocument()
		expect(seen.bodies).toEqual([])
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Periksa 2 isian"])
		expect(screen.getByRole("textbox", { name: "Nama usaha" })).toHaveFocus()
	})

	it("menolak nama usaha 1 huruf dan 10.000 karakter", async () => {
		const { user } = await reachBusiness()
		await user.type(screen.getByRole("textbox", { name: "Nama usaha" }), "K")
		await user.click(screen.getByRole("checkbox", { name: /Aku setuju/ }))
		await user.click(screen.getByRole("button", { name: "Buat akun" }))
		expect(await screen.findByText("Nama usaha minimal 2 huruf.")).toBeInTheDocument()
	})

	it("kembali ke langkah akun tanpa kehilangan isian dan memfokuskan kolom nama", async () => {
		const { user } = await reachBusiness()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		await waitFor(() => expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveFocus())
		expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveValue(REGISTER_VALUES.name)
		expect(passwordBox()).toHaveValue(REGISTER_VALUES.password)
		expect(screen.getByRole("heading", { level: 1, name: "Buat akun PANDU" })).toBeVisible()
	})
})
