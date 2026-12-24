import { expect, type Page } from "@playwright/test"

export const COMPARE_QUESTION = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi"

export const chatLog = (page: Page) => page.getByRole("log", { name: "Percakapan dengan asisten" })

export const composerInput = (page: Page) =>
	page.getByRole("textbox", { name: "Tulis pertanyaan untuk asisten" })

export async function askInChat(page: Page, question: string) {
	await composerInput(page).fill(question)
	await composerInput(page).press("Enter")
}

export async function expectComparisonAnswer(page: Page) {
	const log = chatLog(page)
	await expect(log).toContainText("Coblong paling cocok untuk kedai kopi", { timeout: 20_000 })
	await expect(
		log.getByRole("button", { name: /^Memeriksa 3 kecamatan dalam \d langkah$/ }),
	).toBeVisible()
}
