import { test as base, expect, type Page, type PlaywrightWorkerArgs } from "@playwright/test"

export const AREA_COUNT = 30

const ANONYMOUS_SESSION_CHECK = /status of 401 \((?:Unauthorized)?\) \S+\/api\/auth\/me$/

async function assertApiReady(playwright: PlaywrightWorkerArgs["playwright"], baseURL?: string) {
	const path = "/api/areas?profile=coffee"
	const api = await playwright.request.newContext({ baseURL })
	const response = await api.get(path, { timeout: 10_000 }).catch(() => null)
	const body = response?.ok() ? await response.json().catch(() => null) : null
	await api.dispose()
	if (body?.data?.length === AREA_COUNT) return
	const answer = response ? `HTTP ${response.status()}` : "tidak ada jawaban"
	throw new Error(
		`API PANDU tidak siap di ${baseURL}${path} (${answer}, butuh ${AREA_COUNT} kecamatan). ` +
			"Jalankan Postgres dan Valkey, migrasi, bootstrap, lalu pandu-api dengan nilai " +
			"deploy/env/local.env.example. Bila API tidak di http://127.0.0.1:8080, " +
			"set E2E_API_ORIGIN ke alamatnya.",
	)
}

function watchBrowserErrors(page: Page): string[] {
	const errors: string[] = []
	page.on("console", (message) => {
		if (message.type() !== "error") return
		const entry = `${message.text()} ${message.location().url}`.trim()
		if (!ANONYMOUS_SESSION_CHECK.test(entry)) errors.push(entry)
	})
	page.on("pageerror", (error) => errors.push(error.message))
	return errors
}

export const test = base.extend<{ browserErrors: string[] }, { apiReady: undefined }>({
	apiReady: [
		async ({ playwright }, use, workerInfo) => {
			await assertApiReady(playwright, workerInfo.project.use.baseURL)
			await use(undefined)
		},
		{ scope: "worker", auto: true },
	],
	browserErrors: [
		async ({ page }, use) => {
			const errors = watchBrowserErrors(page)
			await use(errors)
			expect(errors, "galat di konsol browser").toEqual([])
		},
		{ auto: true },
	],
})

export { expect }

export async function expectTheme(page: Page, theme: "light" | "dark") {
	await expect(page.locator("html")).toHaveAttribute("data-theme", theme)
}
