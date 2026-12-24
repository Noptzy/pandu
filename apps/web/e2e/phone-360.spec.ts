import type { Page } from "@playwright/test"
import { signUp } from "./fixtures/account.ts"
import { expect, test } from "./support/test.ts"

const PUBLIC_PATHS = ["/", "/peta", "/masuk", "/daftar"]
const OWNER_PATHS = ["/app/ringkasan", "/app/peta", "/app/produksi", "/app/chat", "/app/pengaturan"]

function findCutOff(): string[] {
	const scrolls = (node: Element | null): boolean => {
		if (!node || node === document.body) return false
		const overflow = getComputedStyle(node).overflowX
		return overflow === "auto" || overflow === "scroll" || scrolls(node.parentElement)
	}
	return [...document.querySelectorAll("button, a, input, h1, h2, h3, p, label, li")]
		.filter((node) => !node.closest(".maplibregl-map, [aria-hidden=true], .sr-only"))
		.filter((node) => {
			const box = node.getBoundingClientRect()
			return box.width > 1 && box.left < window.innerWidth && box.right > window.innerWidth + 1
		})
		.filter((node) => !scrolls(node.parentElement))
		.map((node) => `${node.tagName} ${node.textContent?.trim().slice(0, 40)}`)
}

async function expectFits(page: Page, path: string) {
	await page.goto(path)
	await page.waitForLoadState("networkidle")
	const extra = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)
	expect(extra, `${path} menggulir ke samping`).toBeLessThanOrEqual(0)
	expect(await page.evaluate(findCutOff), `${path} terpotong`).toEqual([])
}

for (const colorScheme of ["light", "dark"] as const) {
	test.describe(`lebar 360 px, tema ${colorScheme}`, () => {
		test.use({ viewport: { width: 360, height: 740 }, colorScheme })

		test("semua halaman muat tanpa terpotong", async ({ page }) => {
			for (const path of PUBLIC_PATHS) await expectFits(page, path)
			await signUp(page)
			for (const path of OWNER_PATHS) await expectFits(page, path)
		})
	})
}
