import { defineConfig, devices } from "@playwright/test"

const localPort = Number(process.env.E2E_WEB_PORT ?? 4173)
const localOrigin = `http://127.0.0.1:${localPort}`
const productionOrigin = process.env.E2E_BASE_URL
const isCi = Boolean(process.env.CI)
const allSpecs = "**/*.spec.ts"

export default defineConfig({
	testDir: "./e2e",
	fullyParallel: true,
	forbidOnly: isCi,
	retries: isCi ? 2 : 0,
	reporter: [["list"], ["html", { open: "never" }]],
	use: {
		trace: "retain-on-failure",
	},
	projects: [
		{
			name: "chrome",
			testMatch: productionOrigin ? [] : allSpecs,
			use: { ...devices["Desktop Chrome"], channel: "chrome", baseURL: localOrigin },
		},
		{
			name: "production",
			testMatch: productionOrigin ? allSpecs : [],
			use: { ...devices["Desktop Chrome"], channel: "chrome", baseURL: productionOrigin },
		},
	],
	webServer: productionOrigin
		? undefined
		: {
				command: `pnpm exec vite build && pnpm exec vite preview --host 127.0.0.1 --port ${localPort} --strictPort`,
				url: localOrigin,
				reuseExistingServer: !isCi,
				timeout: 180_000,
			},
})
