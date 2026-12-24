import type { Page } from "@playwright/test"
import { openFromNav, signUp } from "./fixtures/account.ts"
import {
	askInChat,
	COMPARE_QUESTION,
	chatLog,
	composerInput,
	expectComparisonAnswer,
} from "./support/assistant.ts"
import { areaOption, detailPanel, detailTitle, openPeta } from "./support/peta.ts"
import { expect, test } from "./support/test.ts"

test.use({ colorScheme: "light" })

const FEWEST_QUESTION = "Cari 3 area warung makan dengan pesaing paling sedikit"
const FEWEST_ANSWER = "Tiga kecamatan dengan pesaing warung makan paling sedikit"

const permission = (page: Page) => chatLog(page).getByRole("region", { name: "Menunggu izinmu" })

test("pemilik membandingkan lewat chat, melihat petanya, lalu menyimpan Coblong", async ({
	page,
}) => {
	test.slow()
	await signUp(page)

	await expect(composerInput(page)).toBeVisible()
	await page.getByRole("button", { name: COMPARE_QUESTION }).click()

	await expectComparisonAnswer(page)
	await expect(chatLog(page).getByRole("table")).toContainText("Coblong")
	await expect(chatLog(page).getByRole("button", { name: "Buka di Peta" })).toBeVisible()
	await expect(permission(page)).toBeVisible()
	await expect(page.getByRole("link", { name: /^Chat.+1 menunggu izin$/ })).toBeVisible()

	await page.reload()
	await expect(permission(page)).toBeVisible()

	await openFromNav(page, "Peta")
	const panel = page.getByRole("complementary", { name: "Rincian, incaran, dan perbandingan" })
	await panel.getByRole("tab", { name: /^Incaran/ }).click()
	await expect(panel.getByRole("heading", { name: "Belum ada area incaran" })).toBeVisible()

	await openFromNav(page, "Chat")
	await permission(page).getByRole("button", { name: "Simpan", exact: true }).click()
	await expect(chatLog(page).getByText("Coblong disimpan ke daftar incaran")).toBeVisible()
	await expect(
		page.getByRole("region", { name: "Izin yang sudah kamu putuskan" }).getByText(/Coblong/),
	).toBeVisible()

	await openFromNav(page, "Peta")
	await panel.getByRole("tab", { name: /^Incaran/ }).click()
	await expect(panel.getByRole("button", { name: "Hapus Coblong dari incaran" })).toBeVisible()
	await expect(panel.getByRole("listitem")).toHaveCount(1)
})

test("percakapan lama bisa dibuka lagi setelah halaman dimuat ulang", async ({ page }) => {
	test.slow()
	await signUp(page)
	await askInChat(page, FEWEST_QUESTION)
	await expect(chatLog(page)).toContainText(FEWEST_ANSWER, { timeout: 20_000 })

	await page.reload()
	const history = page.getByRole("complementary", { name: "Riwayat percakapan" })
	await history.getByRole("button", { name: new RegExp(`^${FEWEST_QUESTION}`) }).click()
	await expect(chatLog(page)).toContainText(FEWEST_ANSWER)

	await history.getByRole("button", { name: "Percakapan baru" }).click()
	await expect(chatLog(page)).not.toContainText(FEWEST_ANSWER)
})

test("pengunjung tanpa akun diajak daftar saat menyimpan lewat asisten", async ({ page }) => {
	await openPeta(page)
	await page.getByRole("tab", { name: "Tanya asisten" }).click()

	await askInChat(page, "Simpan Coblong ke daftar incaran")

	const log = chatLog(page)
	await expect(log.getByRole("link", { name: "Daftar gratis" })).toBeVisible({ timeout: 20_000 })
	await expect(log.getByRole("link", { name: "Masuk", exact: true })).toBeVisible()
	await expect(log.getByText(/disimpan ke daftar incaran/)).toHaveCount(0)

	await log.getByRole("link", { name: "Daftar gratis" }).click()
	await expect(page).toHaveURL(/\/daftar/)
})

test("tombol simpan di peta publik mengajak membuat akun", async ({ page }) => {
	await openPeta(page)
	await areaOption(page, "Coblong").click()
	await expect(detailTitle(page, "Coblong")).toBeVisible()

	await detailPanel(page).getByRole("button", { name: "Simpan ke incaran" }).click()

	const dialog = page.getByRole("dialog", { name: "Menyimpan incaran butuh akun gratis" })
	await expect(dialog).toBeVisible()
	await dialog.getByRole("link", { name: "Masuk" }).click()
	await expect(page).toHaveURL(/\/masuk/)
})
