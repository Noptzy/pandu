import { expect, type Locator, type Page } from "@playwright/test"
import { AREA_COUNT, expectTheme, test } from "./test.ts"

export { AREA_COUNT, expectTheme, test }

export const COMPARED = ["Coblong", "Lengkong", "Sukajadi"] as const

export const areaOptions = (page: Page) => page.getByRole("listbox").getByRole("option")

export const areaOption = (page: Page, name: string) =>
	page.getByRole("option", { name: new RegExp(`^${name},`) })

export const listPanel = (page: Page) =>
	page.getByRole("complementary", { name: "Jelajah kecamatan" })

export const detailPanel = (page: Page) =>
	page.getByRole("complementary", { name: "Rincian kecamatan" })

export const detailTitle = (page: Page, name: string) =>
	detailPanel(page).getByRole("heading", { level: 2, name, exact: true })

export const rankMarker = (page: Page, name: string, rank: number) =>
	page.getByRole("button", { name: `${name}, peringkat ${rank}`, exact: true })

export const compareBar = (page: Page) =>
	page.getByRole("region", { name: "Kecamatan yang dibandingkan" })

export const compareTable = (page: Page) =>
	detailPanel(page).getByRole("table", { name: "Perbandingan kecamatan" })

export async function openPeta(page: Page) {
	await page.goto("/peta")
	await expect(areaOptions(page)).toHaveCount(AREA_COUNT)
}

export async function expectComparison(page: Page) {
	await expect(detailTitle(page, "Perbandingan 3 kecamatan")).toBeVisible()
	const table = compareTable(page)
	for (const name of COMPARED) {
		await expect(table.getByRole("columnheader", { name })).toBeVisible()
	}
	await expect(table.getByRole("row", { name: /^Skor/ }).getByRole("cell")).toHaveText([
		"54",
		"48",
		"45",
	])
	await expect(table.getByRole("rowheader")).toHaveText([
		"Skor",
		"Vonis",
		"Permintaan",
		"Kecocokan pelanggan",
		"Persaingan",
		"Akses",
		"Penarik keramaian",
		"Daya beli",
		"Kafe",
		"Calon pelanggan",
	])
	await expect(table.getByRole("columnheader", { name: "Coblong" })).toContainText("Unggul")
	await expect(detailPanel(page)).toContainText("Coblong unggul")
}

export async function pointBelow(marker: Locator, offset: number) {
	let previous = ""
	await expect
		.poll(
			async () => {
				const current = JSON.stringify(await marker.boundingBox())
				const settled = current === previous
				previous = current
				return settled
			},
			{ intervals: [250] },
		)
		.toBe(true)
	const box = await marker.boundingBox()
	if (!box) throw new Error("penanda peringkat tidak terlihat di peta")
	return { x: box.x + box.width / 2, y: box.y + box.height / 2 + offset }
}
