import { openFromNav, signUp } from "./fixtures/account.ts"
import { expect, test } from "./support/test.ts"

test.use({ colorScheme: "light" })

test("ringkasan usaha baru, simpan incaran dari peta, lalu hapus", async ({ page }) => {
	test.slow()
	await signUp(page)

	await openFromNav(page, "Ringkasan")
	const main = page.getByRole("main")
	await expect(main.getByText("Tambahkan menu pertamamu")).toBeVisible()
	await expect(main.getByRole("heading", { name: "Area incaran" })).toBeVisible()

	await openFromNav(page, "Peta")
	const panel = page.getByRole("complementary", { name: "Rincian, incaran, dan perbandingan" })
	await page.getByRole("textbox", { name: "Cari kecamatan" }).fill("Coblong")
	await page
		.getByRole("complementary", { name: "Pencarian dan lapisan peta" })
		.getByRole("button", { name: /^Coblong/ })
		.click()
	await expect(panel.getByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
	await panel.getByRole("button", { name: "Simpan ke incaran" }).click()
	await expect(page.getByText("Coblong disimpan ke incaran")).toBeVisible()
	await expect(panel.getByRole("button", { name: "Sudah di incaran" })).toBeDisabled()

	await openFromNav(page, "Ringkasan")
	await expect(main.getByRole("heading", { name: "1 area incaran" })).toBeVisible()
	await main.getByRole("link", { name: /^Coblong/ }).click()

	await expect(panel.getByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
	await panel.getByRole("tab", { name: /^Incaran/ }).click()
	await panel.getByRole("button", { name: "Hapus Coblong dari incaran" }).click()
	await page.getByRole("dialog").getByRole("button", { name: "Hapus", exact: true }).click()
	await expect(page.getByText("Coblong dihapus dari incaran")).toBeVisible()
	await expect(panel.getByRole("heading", { name: "Belum ada area incaran" })).toBeVisible()
})

test("ganti nama usaha, keluar, lalu masuk lagi langsung ke chat", async ({ page }) => {
	test.slow()
	const account = await signUp(page)
	const menu = () => page.getByRole("button", { name: /^Menu usaha/ })

	await menu().click()
	await page.getByRole("menuitem", { name: "Pengaturan" }).click()
	await page.getByRole("textbox", { name: "Nama usaha" }).fill("Kopi Fajar")
	await page.getByRole("button", { name: "Simpan nama" }).click()
	await expect(page.getByRole("button", { name: "Menu usaha Kopi Fajar" })).toBeVisible()

	await menu().click()
	await page.getByRole("menuitem", { name: "Keluar" }).click()
	await page.waitForURL((url) => !url.pathname.startsWith("/app"))

	await page.goto("/masuk")
	await page.getByRole("textbox", { name: "Email" }).fill(account.email)
	await page.getByLabel("Kata sandi", { exact: true }).fill(account.password)
	await page.getByRole("button", { name: "Masuk", exact: true }).click()
	await page.waitForURL(/\/app\/chat/)
	await expect(page.getByRole("button", { name: "Menu usaha Kopi Fajar" })).toBeVisible()
})
