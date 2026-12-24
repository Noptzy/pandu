import { describe, expect, it } from "vitest"
import { toCardState } from "../card-state.ts"

describe("toCardState", () => {
	it("memuat saat belum ada data dan belum gagal", () => {
		expect(toCardState({ data: undefined, isError: false, isFetching: true })).toBe("loading")
	})

	it("berisi bila data sudah ada, termasuk saat sedang menyegarkan", () => {
		expect(toCardState({ data: { id: 1 }, isError: false, isFetching: true })).toBe("ready")
	})

	it("berisi bila data lama masih ada walau penyegaran gagal", () => {
		expect(toCardState({ data: { id: 1 }, isError: true, isFetching: false })).toBe("ready")
	})

	it("gagal bila tidak ada data dan tidak sedang mencoba lagi", () => {
		expect(toCardState({ data: undefined, isError: true, isFetching: false })).toBe("error")
	})

	it("kembali memuat selama percobaan ulang setelah gagal", () => {
		expect(toCardState({ data: undefined, isError: true, isFetching: true })).toBe("loading")
	})
})
