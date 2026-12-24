import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { describe, expect, it, vi } from "vitest"
import { toCardProblem, toNoticeProblem, toProblemView, toSupportCode } from "../problem-view.ts"

const MISSING = "Tidak ketemu, pilih yang lain."

function apiError(status: number, errors: ApiError["errors"] = []): ApiError {
	return new ApiError({ status, code: "NOT_FOUND", requestId: "abc", errors })
}

describe("toProblemView", () => {
	it("memakai pesan ramah untuk 404 dan tidak menawarkan coba lagi", () => {
		expect(toProblemView(apiError(404), MISSING)).toEqual({ message: MISSING, retryable: false })
	})

	it("menerjemahkan 422 menjadi pesan isian tanpa coba lagi", () => {
		const view = toProblemView(apiError(422, [{ field: "ids", code: "AREA_COUNT" }]), MISSING)
		expect(view.message).toBe("Pilih dua sampai tiga kecamatan untuk dibandingkan.")
		expect(view.retryable).toBe(false)
	})

	it("menawarkan coba lagi untuk galat server dengan pesan umum", () => {
		const view = toProblemView(apiError(500), MISSING)
		expect(view.message).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
		expect(view.retryable).toBe(true)
	})

	it("menawarkan coba lagi saat terlalu banyak permintaan", () => {
		expect(toProblemView(apiError(429), MISSING).retryable).toBe(true)
	})

	it("menawarkan coba lagi saat jaringan putus", () => {
		const view = toProblemView(new NetworkError(NETWORK_REASON.network), MISSING)
		expect(view.retryable).toBe(true)
		expect(view.message).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
	})

	it("tidak pernah membocorkan teks mentah dari galat asing", () => {
		const view = toProblemView(new Error("SELECT * FROM secrets"), MISSING)
		expect(view.message).not.toContain("SELECT")
		expect(view.retryable).toBe(true)
	})
})

const SOURCE = {
	missing: MISSING,
	title: "Belum bisa dimuat",
	retryLabel: "Coba lagi",
	resetLabel: "Kosongkan",
}

describe("toCardProblem", () => {
	it("menyiapkan tombol coba lagi hanya bila galatnya layak diulang", () => {
		const retry = vi.fn()
		const view = toCardProblem({ ...SOURCE, error: apiError(500), retry })
		expect(view.onRetry).toBe(retry)
		expect(view.title).toBe("Belum bisa dimuat")
		expect(view.retryLabel).toBe("Coba lagi")
	})

	it("tidak menyiapkan tombol coba lagi untuk 404 dan memakai pesan kecamatan hilang", () => {
		const view = toCardProblem({ ...SOURCE, error: apiError(404), retry: vi.fn() })
		expect(view.onRetry).toBeNull()
		expect(view.message).toBe(MISSING)
	})

	it("menyertakan aksi kosongkan bila diberikan dan membiarkannya kosong bila tidak", () => {
		const reset = vi.fn()
		expect(toCardProblem({ ...SOURCE, error: apiError(500), retry: vi.fn(), reset }).onReset).toBe(
			reset,
		)
		const plain = toCardProblem({
			error: apiError(500),
			missing: MISSING,
			title: "t",
			retryLabel: "r",
			retry: vi.fn(),
		})
		expect(plain.onReset).toBeNull()
		expect(plain.resetLabel).toBe("")
	})

	it("tidak membocorkan teks mentah dari galat asing", () => {
		const view = toCardProblem({ ...SOURCE, error: new Error("DROP TABLE x"), retry: vi.fn() })
		expect(view.message).not.toContain("DROP")
	})
})

describe("toNoticeProblem", () => {
	it("memberi pesan sendiri tanpa tombol coba lagi", () => {
		const reset = vi.fn()
		const view = toNoticeProblem(
			{ title: "Judul", resetLabel: "Kosongkan", reset },
			"Pesan sendiri",
		)
		expect(view).toMatchObject({
			title: "Judul",
			message: "Pesan sendiri",
			onRetry: null,
			onReset: reset,
		})
	})
})

describe("toSupportCode", () => {
	it("menampilkan kode permintaan yang wajar", () => {
		const error = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
			errors: [],
		})
		expect(toSupportCode(error, "Kode bantuan")).toBe(
			"Kode bantuan: 0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21",
		)
	})

	it.each([
		["kosong", ""],
		["terlalu pendek", "abc"],
		["berisi spasi dan tanda", "tolong <script>alert(1)</script>"],
		["terlalu panjang", "a".repeat(65)],
		["berisi garis miring", "C:\\src\\db.rs"],
	])("menyembunyikan kode permintaan yang %s", (_name, requestId) => {
		const error = new ApiError({ status: 500, code: "INTERNAL_ERROR", requestId, errors: [] })
		expect(toSupportCode(error, "Kode bantuan")).toBeNull()
	})

	it("tidak menampilkan apa pun bila tidak ada kode atau galatnya bukan dari server", () => {
		const error = new ApiError({ status: 500, code: "INTERNAL_ERROR", requestId: null, errors: [] })
		expect(toSupportCode(error, "Kode bantuan")).toBeNull()
		expect(toSupportCode(new NetworkError(NETWORK_REASON.timeout), "Kode bantuan")).toBeNull()
		expect(toSupportCode("galat", "Kode bantuan")).toBeNull()
	})
})
