import { renderHook } from "@testing-library/react"
import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { describe, expect, it, vi } from "vitest"
import { usePetaError } from "../use-peta-error.ts"

const retrySpy = vi.fn()

vi.mock("@web/routes/_hooks", () => ({
	useRetry: (reset: () => void) => () => {
		reset()
		retrySpy()
	},
}))

function setup(error: unknown) {
	const reset = vi.fn()
	const view = renderHook(() =>
		usePetaError({ error: error instanceof Error ? error : new Error("x"), reset }),
	)
	return { view, reset }
}

describe("usePetaError", () => {
	it("memakai pesan ramah untuk galat server tanpa membocorkan teks aslinya", () => {
		const error = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "abc",
			errors: [],
		})
		error.message = "panic: stack trace rahasia"
		const { view } = setup(error)
		expect(view.result.current.message).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(view.result.current.message).not.toContain("rahasia")
		expect(view.result.current.title).toBe("Peta belum bisa dimuat")
	})

	it("memetakan 404 ke pesan data tidak ditemukan", () => {
		const error = new ApiError({ status: 404, code: "NOT_FOUND", requestId: null, errors: [] })
		expect(setup(error).view.result.current.message).toBe("Data tidak ditemukan.")
	})

	it("memakai pesan umum untuk galat jaringan dan galat tak dikenal", () => {
		expect(setup(new NetworkError(NETWORK_REASON.network)).view.result.current.message).toBe(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(setup(new Error("TypeError: x is undefined")).view.result.current.message).toBe(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
	})

	it("mencoba lagi lewat useRetry", () => {
		const { view, reset } = setup(new Error("x"))
		view.result.current.retry()
		expect(reset).toHaveBeenCalledTimes(1)
		expect(retrySpy).toHaveBeenCalled()
	})

	it("menyiapkan kode bantuan dari kode permintaan server", () => {
		const error = new ApiError({
			status: 502,
			code: "UNAVAILABLE",
			requestId: "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
			errors: [],
		})
		expect(setup(error).view.result.current.supportCode).toBe(
			"Kode bantuan: 0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
		)
		expect(setup(new Error("x")).view.result.current.supportCode).toBeNull()
	})
})
