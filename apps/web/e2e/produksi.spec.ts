import { readFile } from "node:fs/promises"
import type { Page } from "@playwright/test"
import { openFromNav, signUp } from "./fixtures/account.ts"
import { expect, test } from "./support/test.ts"

const DAY_MS = 86_400_000
const PHONE = { width: 375, height: 812 }
const DESKTOP = { width: 1280, height: 720 }
const JAKARTA_DAY = new Intl.DateTimeFormat("en-CA", { timeZone: "Asia/Jakarta" })

type Menu = { name: string; price: string; cost: string }

const MENUS: readonly Menu[] = [
	{ name: "Es Kopi Susu", price: "22000", cost: "14000" },
	{ name: "Croffle", price: "30000", cost: "8000" },
]

async function salesFile(): Promise<Buffer> {
	const template = await readFile(new URL("./fixtures/sales.csv", import.meta.url), "utf8")
	const dated = template.replace(/H-(\d+)/g, (_, days) =>
		JAKARTA_DAY.format(new Date(Date.now() - Number(days) * DAY_MS)),
	)
	return Buffer.from(dated)
}

async function addMenu(page: Page, menu: Menu) {
	await page.getByRole("button", { name: "Tambah menu", exact: true }).first().click()
	const dialog = page.getByRole("dialog", { name: "Tambah menu" })
	await dialog.getByRole("textbox", { name: "Nama menu" }).fill(menu.name)
	await dialog.getByRole("textbox", { name: "Harga jual (Rp)" }).fill(menu.price)
	await dialog.getByRole("textbox", { name: "Modal per porsi (Rp)" }).fill(menu.cost)
	await dialog.getByRole("textbox", { name: "Stok sekarang" }).fill("0")
	await dialog.getByRole("textbox", { name: "Tahan berapa hari" }).fill("2")
	await dialog.getByRole("button", { name: "Periksa" }).click()
	await dialog.getByRole("button", { name: "Simpan menu" }).click()
	await expect(dialog).toBeHidden()
	await expect(page.getByRole("table").getByText(menu.name)).toBeVisible()
}

function rankedRow(page: Page, position: number) {
	return page
		.getByRole("table", { name: "Prioritas produksi besok" })
		.getByRole("row")
		.filter({ has: page.getByRole("button", { name: /^Hitungan / }) })
		.nth(position)
}

async function expectNoSidewaysScrollOnPhone(page: Page) {
	await page.setViewportSize(PHONE)
	await expect
		.poll(() => page.evaluate(() => document.documentElement.scrollWidth))
		.toBe(PHONE.width)
	await page.setViewportSize(DESKTOP)
}

const openTab = (page: Page, name: string) => page.getByRole("tab", { name, exact: true }).click()

test.use({ colorScheme: "light" })

test("menu, impor CSV contoh, ganti preset, lalu pakai rencana", async ({ page }) => {
	test.slow()
	await signUp(page)
	await openFromNav(page, "Produksi")
	await expect(page.getByText("Belum ada menu", { exact: true })).toBeVisible()

	await openTab(page, "Menu")
	for (const menu of MENUS) await addMenu(page, menu)
	await expectNoSidewaysScrollOnPhone(page)

	await openTab(page, "Penjualan")
	const chooser = page.waitForEvent("filechooser")
	await page.getByRole("button", { name: "Pilih file CSV atau Excel" }).click()
	const picked = await chooser
	await picked.setFiles({ name: "sales.csv", mimeType: "text/csv", buffer: await salesFile() })
	const preview = page.getByRole("dialog", { name: "Periksa sebelum menyimpan" })
	await expect(preview).toContainText("9 baris dibaca")
	await preview.getByRole("button", { name: "Simpan 6 baris" }).click()
	await expect(preview).toBeHidden()
	await expect(page.getByText("6 baris penjualan disimpan")).toBeVisible()

	await openTab(page, "Prioritas besok")
	await expect(rankedRow(page, 0)).toContainText("Es Kopi Susu")
	await expect(rankedRow(page, 1)).toContainText("Croffle")

	await openTab(page, "Bobot")
	await page.getByText("Fokus keuntungan", { exact: true }).click()
	await page.getByRole("button", { name: "Simpan bobot" }).click()
	await expect(page.getByText("Bobot disimpan")).toBeVisible()

	await openTab(page, "Prioritas besok")
	await expect(page.getByText(/fokus keuntungan/)).toBeVisible()
	await expect(rankedRow(page, 0)).toContainText("Croffle")

	await page.getByRole("button", { name: "Pakai rencana" }).click()
	const dialog = page.getByRole("dialog", { name: "Pakai rencana ini untuk besok?" })
	await dialog.getByRole("button", { name: "Pakai rencana" }).click()
	await expect(page.getByText("Rencana besok dipakai")).toBeVisible()
	await expect(dialog).toBeHidden()

	await openFromNav(page, "Ringkasan")
	await expect(page.getByRole("main").getByText(/^Rencana .+ dipakai$/)).toBeVisible()
})
