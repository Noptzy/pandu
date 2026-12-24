import { describe, expect, it } from "vitest"
import { cleanNote, cleanNotes, confidenceNote } from "../card-notes.ts"

describe("cleanNote", () => {
	it("membuang judul yang tertulis dua kali", () => {
		expect(
			cleanNote(
				"Pembangkit kunjungan: Pembangkit kunjungan (kampus, kantor, mal, sekolah): 20 kampus, 150 kantor.",
			),
		).toBe("Pembangkit kunjungan (kampus, kantor, mal, sekolah): 20 kampus, 150 kantor.")
	})

	it("membiarkan kalimat yang judulnya berbeda", () => {
		const note = "Potensi permintaan: Calon pelanggan sekitar 96.890 orang."
		expect(cleanNote(note)).toBe(note)
	})

	it("memangkas spasi di tepi dan tidak gagal pada teks kosong", () => {
		expect(cleanNote("  halo  ")).toBe("halo")
		expect(cleanNote("")).toBe("")
	})

	it("mengembalikan teks sangat panjang tanpa terpotong", () => {
		const long = `Judul: ${"a".repeat(5000)}`
		expect(cleanNote(long)).toBe(long)
	})
})

describe("cleanNotes", () => {
	it("membuang catatan kosong, menjaga urutan, dan memberi nomor tetap", () => {
		expect(cleanNotes(["satu", "   ", "", "dua"], "alasan")).toEqual([
			{ id: "alasan-0", text: "satu" },
			{ id: "alasan-1", text: "dua" },
		])
	})

	it("memberi nomor berbeda pada kalimat yang sama persis", () => {
		const ids = cleanNotes(["sama", "sama"], "risiko").map((note) => note.id)
		expect(new Set(ids).size).toBe(2)
	})

	it("menerima daftar kosong", () => {
		expect(cleanNotes([], "x")).toEqual([])
	})
})

describe("confidenceNote", () => {
	it("menulis tingkat keyakinan dengan huruf kecil", () => {
		expect(confidenceNote("Tinggi")).toBe("Keyakinan data tinggi")
	})

	it("menghilangkan catatan bila tingkat kosong", () => {
		expect(confidenceNote("   ")).toBeNull()
		expect(confidenceNote("")).toBeNull()
	})
})
