import { randomUUID } from "node:crypto"
import { expect, type Page } from "@playwright/test"

export type Account = {
	name: string
	email: string
	password: string
	businessName: string
}

export function newAccount(): Account {
	const tag = randomUUID().slice(0, 8)
	return {
		name: "Rani Lestari",
		email: `e2e-${tag}@pandu.test`,
		password: randomUUID(),
		businessName: `Kopi Uji ${tag}`,
	}
}

async function register(page: Page, account: Account) {
	await page.goto("/daftar")
	await page.getByRole("textbox", { name: "Nama kamu" }).fill(account.name)
	await page.getByRole("textbox", { name: "Email" }).fill(account.email)
	await page.getByLabel("Kata sandi", { exact: true }).fill(account.password)
	await page.getByRole("button", { name: "Lanjut" }).click()
	await page.getByRole("textbox", { name: "Nama usaha" }).fill(account.businessName)
	await page.getByRole("checkbox", { name: /Aku setuju/ }).press("Space")
	await page.getByRole("button", { name: "Buat akun" }).click()
	await page.waitForURL(/\/sambutan/)
}

async function answerWelcome(page: Page) {
	const next = page.getByRole("button", { name: "Lanjut", exact: true })
	await page.getByRole("radio", { name: /Baru mau buka/ }).press("Space")
	await next.click()
	await expect(page.getByRole("heading", { level: 1, name: /Usaha F&B apa/ })).toBeFocused()
	await page.getByRole("radio", { name: "Kedai kopi" }).press("Space")
	await next.click()
	await expect(page.getByRole("heading", { level: 1, name: /Siapa pelangganmu/ })).toBeFocused()
	await page.getByRole("checkbox", { name: "Mahasiswa" }).press("Space")
	await page.getByRole("radio", { name: /Menengah/ }).press("Space")
	await page.getByRole("button", { name: "Lihat hasil" }).click()
	await page.getByRole("button", { name: "Mulai pakai PANDU" }).click()
	await page.waitForURL(/\/app\/chat/)
}

export async function signUp(page: Page): Promise<Account> {
	const account = newAccount()
	await register(page, account)
	await answerWelcome(page)
	await expect(
		page.getByRole("button", { name: `Menu usaha ${account.businessName}` }),
	).toBeVisible()
	return account
}

type Destination = "Chat" | "Ringkasan" | "Peta" | "Produksi"

export async function openFromNav(page: Page, name: Destination) {
	await page
		.getByRole("navigation", { name: "Menu dashboard" })
		.getByRole("link", { name: new RegExp(`^${name}`) })
		.click()
	await page.waitForURL(new RegExp(`/app/${name.toLowerCase()}`))
}
