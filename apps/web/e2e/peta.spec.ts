import { expect, type Page } from "@playwright/test"
import {
	AREA_COUNT,
	areaOption,
	areaOptions,
	COMPARED,
	compareBar,
	detailPanel,
	detailTitle,
	expectComparison,
	expectTheme,
	openPeta,
	pointBelow,
	rankMarker,
	test,
} from "./support/peta.ts"

const PROMPT = "Pilih kecamatan untuk melihat rinciannya"
const BELOW_MARKER = 24

async function clickMapBelow(page: Page, area: string, rank: number) {
	await expect(async () => {
		const { x, y } = await pointBelow(rankMarker(page, area, rank), BELOW_MARKER)
		const target = await page.evaluate(
			([left, top]) => document.elementFromPoint(left, top)?.tagName,
			[x, y] as const,
		)
		expect(target).toBe("CANVAS")
		await page.mouse.click(x, y)
		await expect(detailTitle(page, area)).toBeVisible({ timeout: 1_000 })
	}).toPass({ timeout: 25_000 })
}

test.describe("peta publik", () => {
	test.use({ colorScheme: "light" })

	test("membuka peta berisi 30 kecamatan dan lima penanda peringkat", async ({ page }) => {
		await openPeta(page)

		await expect(
			page.getByRole("heading", { level: 1, name: "Peta F&B Kota Bandung" }),
		).toBeVisible()
		await expect(page.getByRole("region", { name: "Peta interaktif" })).toBeVisible()
		await expect(page.getByRole("button", { name: /, peringkat [1-5]$/ })).toHaveCount(5)
		await expect(areaOptions(page).first()).toContainText("Kiaracondong")
		await expect(areaOptions(page).first()).toContainText("29 kafe")
		await expect(page.getByRole("region", { name: "Keterangan warna peta" })).toBeVisible()
		await expect(detailTitle(page, "Kiaracondong")).toBeVisible()
		await expect(page).toHaveURL(/[?&]area=15(&|$)/)
	})

	test("memilih kecamatan dari daftar membuka rinciannya", async ({ page }) => {
		await openPeta(page)

		await areaOption(page, "Coblong").click()

		await expect(detailTitle(page, "Coblong")).toBeVisible()
		await expect(detailPanel(page)).toContainText("Peringkat 12 dari 30 untuk kedai kopi")
		await expect(
			detailPanel(page).getByRole("heading", { name: "Enam faktor, dibanding kecamatan lain" }),
		).toBeVisible()
		await expect(areaOption(page, "Coblong")).toHaveAttribute("aria-selected", "true")
		await expect(page).toHaveURL(/[?&]area=1(&|$)/)

		await detailPanel(page).getByRole("button", { name: "Tutup rincian" }).click()
		await expect(detailPanel(page)).toContainText(PROMPT)
		await expect(page).not.toHaveURL(/area=/)
	})

	test("klik poligon di peta memilih kecamatan, juga setelah ganti tema", async ({ page }) => {
		await openPeta(page)
		await detailPanel(page).getByRole("button", { name: "Tutup rincian" }).click()
		await expect(detailPanel(page)).toContainText(PROMPT)

		await clickMapBelow(page, "Kiaracondong", 1)
		await expect(areaOption(page, "Kiaracondong")).toHaveAttribute("aria-selected", "true")

		await detailPanel(page).getByRole("button", { name: "Tutup rincian" }).click()
		await expect(detailPanel(page)).toContainText(PROMPT)
		await page.getByRole("button", { name: "Ganti ke mode gelap" }).click()
		await expectTheme(page, "dark")

		await clickMapBelow(page, "Kiaracondong", 1)
	})

	test("membandingkan tiga kecamatan menampilkan tabelnya", async ({ page }) => {
		await openPeta(page)

		for (const name of COMPARED) {
			await areaOption(page, name).click()
			await expect(detailTitle(page, name)).toBeVisible()
			await detailPanel(page).getByRole("button", { name: "Bandingkan", exact: true }).click()
			await expect(detailPanel(page).getByRole("button", { name: "Dibandingkan" })).toHaveAttribute(
				"aria-pressed",
				"true",
			)
		}
		await compareBar(page).getByRole("button", { name: "Lihat perbandingan" }).click()

		await expectComparison(page)
		await expect(compareBar(page)).toBeHidden()
	})

	test("berpindah antara tiga mode mewarnai ulang daftar, peta, dan legenda", async ({ page }) => {
		await openPeta(page)
		const modes = page.getByRole("radiogroup", { name: "Warnai kecamatan berdasarkan" })
		const legend = page.getByRole("region", { name: "Keterangan warna peta" })
		const pick = async (label: string) => {
			await modes.getByText(label, { exact: true }).click()
			await expect(modes.getByRole("radio", { name: label })).toBeChecked()
		}

		await pick("Skor warung makan")
		await expect(page.getByRole("heading", { name: "Peringkat untuk warung makan" })).toBeVisible()
		await expect(legend).toContainText("Skor warung makan")
		await expect(rankMarker(page, "Bandung Kulon", 2)).toBeVisible()
		await expect(page).toHaveURL(/mode=makan/)

		await pick("Kepadatan F&B")
		await expect(page.getByRole("heading", { name: "Kecamatan terpadat usaha F&B" })).toBeVisible()
		await expect(legend).toContainText("Kepadatan usaha F&B")
		await expect(rankMarker(page, "Bandung Wetan", 1)).toBeVisible()
		await expect(page).toHaveURL(/mode=sebaran/)
		await expect(areaOption(page, "Bandung Wetan")).toContainText(/[\d.]+ usaha/)
		await areaOption(page, "Bandung Wetan").click()
		await expect(detailPanel(page)).toContainText(`Terpadat ke-1 dari ${AREA_COUNT} kecamatan`)

		await pick("Skor kedai kopi")
		await expect(page.getByRole("heading", { name: "Peringkat untuk kedai kopi" })).toBeVisible()
		await expect(rankMarker(page, "Bojongloa Kaler", 2)).toBeVisible()
		await expect(page).not.toHaveURL(/mode=/)
		await expect(detailPanel(page)).toContainText("untuk kedai kopi")
	})

	test("laci Cara menilai menjelaskan bobot, data, dan pertanyaan umum", async ({ page }) => {
		await openPeta(page)
		await page.getByRole("button", { name: "Cara menilai" }).click()

		const drawer = page.getByRole("dialog", { name: "Cara PANDU menilai area" })
		for (const name of [
			"Bobot bawaan kedai kopi",
			"Data dan privasi",
			"Pertanyaan yang sering muncul",
		]) {
			await expect(drawer.getByRole("heading", { name })).toBeAttached()
		}
		await drawer.getByRole("button", { name: "Bisa dibuka di HP?" }).click()
		await expect(drawer.getByText("muncul dari bawah layar")).toBeVisible()
		await drawer.getByRole("button", { name: "Tutup" }).click()
		await expect(drawer).toBeHidden()
	})

	test("mencari kecamatan berdasarkan nama", async ({ page }) => {
		await openPeta(page)
		const search = page.getByRole("textbox", { name: "Cari kecamatan" })

		await search.fill("  CIBEUNYING ")
		await expect(areaOptions(page)).toContainText(["Cibeunying Kidul", "Cibeunying Kaler"])
		await expect(areaOptions(page)).toHaveCount(2)

		await search.press("Enter")
		await expect(detailTitle(page, "Cibeunying Kidul")).toBeVisible()

		await search.fill("<b>%_</b>")
		await expect(page.getByText("Tidak ada kecamatan yang cocok")).toBeVisible()
		await expect(areaOptions(page)).toHaveCount(0)

		await page.getByRole("button", { name: "Hapus pencarian" }).click()
		await expect(search).toHaveValue("")
		await expect(areaOptions(page)).toHaveCount(AREA_COUNT)
	})
})
