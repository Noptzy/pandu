import { expect, type Locator, type Page } from "@playwright/test"
import {
	areaOption,
	COMPARED,
	compareBar,
	compareTable,
	detailPanel,
	detailTitle,
	expectComparison,
	expectTheme,
	listPanel,
	openPeta,
	test,
} from "./support/peta.ts"

const PHONE = { width: 375, height: 812 }
const SCHEMES = ["light", "dark"] as const

async function expectBottomSheet(sheet: Locator) {
	await expect(sheet).toBeVisible()
	await expect
		.poll(async () => {
			const box = await sheet.boundingBox()
			return box && [box.x, box.width, box.y + box.height].map(Math.round)
		})
		.toEqual([0, PHONE.width, PHONE.height])
}

async function sheetHeight(sheet: Locator) {
	return Math.round((await sheet.boundingBox())?.height ?? 0)
}

async function expectNoSidewaysScroll(page: Page, sheet: Locator) {
	const pageOverflow = await page.evaluate(
		() =>
			Math.max(document.documentElement.scrollWidth, document.body.scrollWidth) - window.innerWidth,
	)
	expect(pageOverflow, "halaman bisa digulir ke samping").toBeLessThanOrEqual(0)

	const offenders = await sheet.evaluate((root) =>
		[root, ...root.querySelectorAll<HTMLElement>("*")].flatMap((node) => {
			const box = node.getBoundingClientRect()
			const scrolls =
				["auto", "scroll"].includes(getComputedStyle(node).overflowX) &&
				node.scrollWidth > node.clientWidth + 1
			const sticksOut = box.width > 1 && (box.left < -1 || box.right > window.innerWidth + 1)
			return scrolls || sticksOut ? [`${node.tagName} ${node.textContent?.slice(0, 40)}`] : []
		}),
	)
	expect(offenders, "isi lembar bawah melebar ke samping").toEqual([])
}

for (const colorScheme of SCHEMES) {
	test.describe(`peta di HP 375 x 812, tema ${colorScheme}`, () => {
		test.use({ colorScheme, viewport: PHONE, hasTouch: true })

		test("daftar dan rincian bekerja sebagai lembar bawah", async ({ page }) => {
			await openPeta(page)
			await expectTheme(page, colorScheme)
			const list = listPanel(page)
			await expectBottomSheet(list)
			await expectNoSidewaysScroll(page, list)
			const short = await sheetHeight(list)
			expect(short).toBeLessThan(PHONE.height / 2)

			await list.getByRole("button", { name: "Perbesar panel" }).tap()
			await expect.poll(() => sheetHeight(list)).toBeGreaterThan(PHONE.height * 0.75)
			await list.getByRole("button", { name: "Perkecil panel" }).tap()
			await expect.poll(() => sheetHeight(list)).toBe(short)

			await expect(detailPanel(page)).toBeHidden()
			await areaOption(page, "Coblong").tap()
			await expect(detailTitle(page, "Coblong")).toBeVisible()
			await expectBottomSheet(detailPanel(page))
			await expectNoSidewaysScroll(page, detailPanel(page))

			await detailPanel(page).getByRole("button", { name: "Tutup rincian" }).tap()
			await expect(detailPanel(page)).toBeHidden()
			await expectBottomSheet(list)
		})

		test("perbandingan tiga kecamatan muat di lembar bawah", async ({ page }) => {
			await openPeta(page)

			for (const name of COMPARED) {
				await areaOption(page, name).tap()
				await expect(detailTitle(page, name)).toBeVisible()
				await detailPanel(page).getByRole("button", { name: "Bandingkan", exact: true }).tap()
				await detailPanel(page).getByRole("button", { name: "Tutup rincian" }).tap()
				await expect(detailPanel(page)).toBeHidden()
			}
			await compareBar(page).getByRole("button", { name: "Lihat perbandingan" }).tap()

			await expectComparison(page)
			await expectBottomSheet(detailPanel(page))
			await compareTable(page).scrollIntoViewIfNeeded()
			await expectNoSidewaysScroll(page, detailPanel(page))
		})
	})
}
