import type { Page } from "@playwright/test"
import { COMPARE_QUESTION, chatLog, expectComparisonAnswer } from "./support/assistant.ts"
import { detailTitle } from "./support/peta.ts"
import { expect, expectTheme as expectRootTheme, test } from "./support/test.ts"

const HERO_TITLE = "Sebelum sewa tempat, cek dulu peta F&B Bandung"
const PHONE_VIEWPORT = { width: 375, height: 812 }
const SCHEMES = ["light", "dark"] as const

function openLanding(page: Page) {
	return page.goto("/")
}

function toggleToDark(page: Page) {
	return page.getByRole("button", { name: "Ganti ke mode gelap" })
}

function toggleToLight(page: Page) {
	return page.getByRole("button", { name: "Ganti ke mode terang" })
}

async function expectTheme(page: Page, theme: "light" | "dark") {
	const root = page.locator("html")
	await expectRootTheme(page, theme)
	if (theme === "dark") await expect(root).toHaveClass(/(^|\s)dark(\s|$)/)
	else await expect(root).not.toHaveClass(/(^|\s)dark(\s|$)/)
}

async function scrollThroughPage(page: Page) {
	await page.evaluate(async () => {
		const step = window.innerHeight
		for (let y = 0; y < document.documentElement.scrollHeight; y += step) {
			window.scrollTo(0, y)
			await new Promise((resolve) => setTimeout(resolve, 60))
		}
		window.scrollTo(0, 0)
	})
}

test.describe("halaman depan", () => {
	test.use({ colorScheme: "light" })

	test("menampilkan judul hero dan ajakan membuka peta", async ({ page }) => {
		await openLanding(page)

		await expect(page.getByRole("heading", { level: 1, name: HERO_TITLE })).toBeVisible()
		const openMap = page.getByRole("link", { name: "Buka peta Bandung" }).first()
		await expect(openMap).toBeVisible()
		await expect(openMap).toHaveAttribute("href", "/peta")
		await expect(page.getByRole("link", { name: "Daftar gratis" }).first()).toBeVisible()
	})

	test("memilih kecamatan di peta kecil menampilkan skornya", async ({ page }) => {
		await openLanding(page)

		await page.getByRole("radio", { name: /^Coblong/ }).click({ force: true })

		const strip = page.getByRole("main")
		await expect(strip.getByText("Coblong", { exact: true }).first()).toBeVisible()
		await expect(page.getByRole("radio", { name: /^Coblong/ })).toBeChecked()
	})

	test("tombol tema mengganti tema dan pilihannya bertahan setelah muat ulang", async ({
		page,
	}) => {
		await openLanding(page)
		await expectTheme(page, "light")

		await toggleToDark(page).click()
		await expectTheme(page, "dark")
		await expect(toggleToLight(page)).toBeVisible()

		await page.reload()
		await expect(page.getByRole("heading", { level: 1, name: HERO_TITLE })).toBeVisible()
		await expectTheme(page, "dark")
		await expect(toggleToLight(page)).toBeVisible()

		await toggleToLight(page).click()
		await expectTheme(page, "light")

		await page.reload()
		await expectTheme(page, "light")
	})

	test("pilihan tema pengguna mengalahkan preferensi gelap dari sistem", async ({ page }) => {
		await page.emulateMedia({ colorScheme: "dark" })
		await openLanding(page)
		await expectTheme(page, "dark")

		await toggleToLight(page).click()
		await expectTheme(page, "light")

		await page.reload()
		await expectTheme(page, "light")
	})

	test("tidak ada galat konsol saat membuka, menggulir, dan mengganti tema", async ({ page }) => {
		await openLanding(page)
		await expect(page.getByRole("heading", { level: 1, name: HERO_TITLE })).toBeVisible()
		await scrollThroughPage(page)
		await toggleToDark(page).click()
		await expectTheme(page, "dark")
		await scrollThroughPage(page)
		await page.reload()
		await expect(page.getByRole("heading", { level: 1, name: HERO_TITLE })).toBeVisible()
	})

	test("pertanyaan di halaman depan membuka peta dan asisten menjalankannya", async ({ page }) => {
		await openLanding(page)

		const ask = page.getByRole("form", { name: "Tanya asisten PANDU" })
		await ask.getByRole("textbox").fill(COMPARE_QUESTION)
		await ask.getByRole("button", { name: "Kirim" }).click()

		await expect(page).toHaveURL(/\/peta/)
		await expect(page.getByRole("tab", { name: "Tanya asisten" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
		await expect(chatLog(page).getByText(COMPARE_QUESTION, { exact: true })).toBeVisible()
		await expectComparisonAnswer(page)
		await expect(detailTitle(page, "Perbandingan 3 kecamatan")).toBeVisible()
		await expect(page).not.toHaveURL(/tanya=/)
	})
})

for (const colorScheme of SCHEMES) {
	test.describe(`layar HP 375 px, tema ${colorScheme}`, () => {
		test.use({ colorScheme, viewport: PHONE_VIEWPORT })

		test("tidak ada gulir horizontal", async ({ page }) => {
			await openLanding(page)
			await expect(page.getByRole("heading", { level: 1, name: HERO_TITLE })).toBeVisible()
			await scrollThroughPage(page)

			const overflow = await page.evaluate(() => ({
				root: document.documentElement.scrollWidth - document.documentElement.clientWidth,
				body: document.body.scrollWidth - document.documentElement.clientWidth,
			}))

			expect(overflow.root).toBeLessThanOrEqual(0)
			expect(overflow.body).toBeLessThanOrEqual(0)
		})
	})
}
