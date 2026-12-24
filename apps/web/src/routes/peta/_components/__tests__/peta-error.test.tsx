import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"
import { PetaError } from "../peta-error.tsx"

const FRIENDLY = "Layanan sedang bermasalah, coba lagi sebentar."

async function setup(error: Error) {
	const reset = vi.fn()
	const router = renderInRouter(<PetaError error={error} reset={reset} />)
	await screen.findByRole("heading", { level: 1 })
	const invalidate = vi.spyOn(router, "invalidate").mockResolvedValue(undefined)
	return { reset, invalidate, user: userEvent.setup() }
}

function apiError(status: number, code: "INTERNAL_ERROR" | "NOT_FOUND" = "INTERNAL_ERROR") {
	return new ApiError({ status, code, requestId: "req-1", errors: [] })
}

describe("PetaError", () => {
	it("menjelaskan masalah dengan bahasa biasa dan menawarkan langkah berikutnya", async () => {
		await setup(apiError(500))
		expect(screen.getByRole("heading", { level: 1, name: "Peta belum bisa dimuat" })).toBeVisible()
		expect(screen.getByRole("alert")).toHaveTextContent(FRIENDLY)
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeVisible()
		expect(screen.getByRole("link", { name: "Kembali ke beranda" })).toHaveAttribute("href", "/")
	})

	it("tidak pernah menampilkan teks mentah dari server atau galat", async () => {
		const error = apiError(500)
		error.message = "FATAL: password authentication failed for user pandu"
		await setup(error)
		expect(document.body).not.toHaveTextContent("FATAL")
		expect(document.body).not.toHaveTextContent("req-1")
		expect(document.body).not.toHaveTextContent("500")
	})

	it("memetakan 404 ke pesan data tidak ditemukan", async () => {
		await setup(apiError(404, "NOT_FOUND"))
		expect(screen.getByRole("alert")).toHaveTextContent("Data tidak ditemukan.")
	})

	it("memakai pesan umum untuk jaringan putus dan galat tak dikenal", async () => {
		await setup(new NetworkError(NETWORK_REASON.network))
		expect(screen.getByRole("alert")).toHaveTextContent(FRIENDLY)
	})

	it("tidak membocorkan galat program biasa", async () => {
		await setup(new TypeError("Cannot read properties of undefined (reading 'features')"))
		expect(document.body).not.toHaveTextContent("Cannot read")
		expect(screen.getByRole("alert")).toHaveTextContent(FRIENDLY)
	})

	it("mencoba lagi dengan mereset batas galat lalu memuat ulang rute", async () => {
		const { reset, invalidate, user } = await setup(apiError(500))
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(reset).toHaveBeenCalledTimes(1)
		expect(invalidate).toHaveBeenCalledTimes(1)
	})

	it("bisa dijangkau dan dijalankan dengan papan ketik", async () => {
		const { reset, user } = await setup(apiError(500))
		await user.tab()
		expect(screen.getByRole("button", { name: "Coba lagi" })).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(reset).toHaveBeenCalledTimes(1)
	})

	it("menampilkan kode bantuan kecil bila server menyertakan kode permintaan", async () => {
		const error = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
			errors: [],
		})
		await setup(error)
		const code = screen.getByText("Kode bantuan: 0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21")
		expect(code).toBeVisible()
		expect(code.tagName).toBe("SMALL")
		expect(code).toHaveClass("[overflow-wrap:anywhere]")
	})

	it("tidak menampilkan kode bantuan bila tidak ada atau bentuknya mencurigakan", async () => {
		const hostile = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "<img src=x onerror=alert(1)>",
			errors: [],
		})
		await setup(hostile)
		expect(screen.queryByText(/Kode bantuan/)).toBeNull()
		expect(document.body).not.toHaveTextContent("onerror")
	})

	it("tidak menampilkan kode bantuan untuk jaringan putus", async () => {
		await setup(new NetworkError(NETWORK_REASON.timeout))
		expect(screen.queryByText(/Kode bantuan/)).toBeNull()
	})
})
