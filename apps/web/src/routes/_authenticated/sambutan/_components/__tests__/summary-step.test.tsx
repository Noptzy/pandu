import { screen, within } from "@testing-library/react"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { beforeEach, describe, expect, it } from "vitest"
import { SummaryStep } from "../summary-step.tsx"

setupApiServer()
beforeEach(resetWelcome)
const TITLE = "Peta sudah disesuaikan untuk usahamu"

function rowsOf() {
	return [...document.querySelectorAll("dl > div")].map((row) => row.textContent)
}

describe("SummaryStep", { timeout: 20_000 }, () => {
	it("lists the answers of a running business with its kecamatan and the real score note", async () => {
		patchWelcome({
			stage: "jalan",
			areaId: 15,
			fnbType: "kopi",
			customers: ["mahasiswa", "keluarga"],
		})
		await renderPart(<SummaryStep />, TITLE)
		await screen.findByText("Kiaracondong")
		expect(rowsOf()).toEqual([
			"Tahap usahaSudah jalan",
			"Lokasi sekarangKiaracondong",
			"Jenis usahaKedai kopi",
			"Pelanggan utamaMahasiswa, Keluarga",
			"Kisaran hargaMenengah",
			"Profil skorKedai kopi, 6 faktor",
		])
		expect(
			await screen.findByText(/Kiaracondong mendapat skor 70 untuk kedai kopi/),
		).toBeInTheDocument()
	})

	it("skips the location row and names the top three for a new business", async () => {
		patchWelcome({ stage: "baru", fnbType: "makan" })
		await renderPart(<SummaryStep />, TITLE)
		expect(rowsOf()).not.toContain("Lokasi sekarang")
		expect(within(document.body).getByText("Belum dipilih")).toBeInTheDocument()
		expect(await screen.findByText(/Tiga area teratas untuk warung makan:/)).toBeInTheDocument()
	})

	it("keeps a long customer list inside its row", async () => {
		patchWelcome({
			stage: "baru",
			fnbType: "kopi",
			customers: ["mahasiswa", "pekerja_kantor", "keluarga", "wisatawan"],
		})
		await renderPart(<SummaryStep />, TITLE)
		expect(screen.getByText("Mahasiswa, Pekerja kantor, Keluarga, Wisatawan")).toHaveClass(
			"[overflow-wrap:anywhere]",
		)
	})
})
