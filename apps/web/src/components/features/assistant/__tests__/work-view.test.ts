import { describe, expect, it } from "vitest"
import { ASSISTANT_COPY } from "../assistant-copy.ts"
import { toWorkView } from "../work-view.ts"
import { answered, mapOf, stepsOf, turnWith } from "./turn-samples.ts"

describe("toWorkView", () => {
	it("menyebut sedang membaca sebelum ada rencana", () => {
		expect(toWorkView(turnWith({}))).toMatchObject({
			label: ASSISTANT_COPY.reading,
			isRunning: true,
			steps: [],
		})
	})

	it("menyebut langkah yang sedang jalan dan menyimpan yang sudah lewat", () => {
		const [first, second] = stepsOf("Cari", "Hitung")
		if (!first || !second) throw new Error("langkah kosong")
		const view = toWorkView(turnWith({ steps: [first, { ...second, state: "doing" }] }))
		expect(view?.label).toBe("Hitung")
		expect(view?.steps.map((step) => step.title)).toEqual(["Cari"])
	})

	it("merangkum pekerjaan setelah selesai", () => {
		const turn = answered({ map: mapOf(1, [1, 2, 3]), steps: stepsOf("Cari", "Hitung") })
		expect(toWorkView(turn)?.label).toBe("Memeriksa 3 kecamatan dalam 2 langkah")
	})

	it("tidak menampilkan baris kerja saat gagal atau tanpa langkah", () => {
		expect(toWorkView(answered({ steps: [] }))).toBeNull()
		expect(toWorkView(turnWith({ running: false, failure: "putus" }))).toBeNull()
	})
})
