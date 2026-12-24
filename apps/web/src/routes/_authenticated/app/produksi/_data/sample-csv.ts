import { jakartaDay } from "./format.ts"

export const SAMPLE_FILE_NAME = "contoh-penjualan.csv"

type SampleProduct = { name: string; price: number }

const FALLBACK: SampleProduct[] = [
	{ name: "Es Kopi Susu", price: 22_000 },
	{ name: "Seblak", price: 18_000 },
	{ name: "Croffle", price: 20_000 },
]

const PRODUCTS = 3
const DAYS = [1, 2, 3]
const FORMULA_START = /^[=+\-@]/

function cell(value: string): string {
	return /[",\r\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value
}

export function buildSampleCsv(menu: readonly SampleProduct[], now: Date = new Date()): string {
	const safe = menu.filter((item) => !FORMULA_START.test(item.name)).slice(0, PRODUCTS)
	const products = safe.length > 0 ? safe : FALLBACK
	const rows = DAYS.flatMap((daysAgo) =>
		products.map((product, index) => {
			const quantity = 5 + index * 3 + daysAgo
			const day = jakartaDay(now, daysAgo)
			return `${day},${cell(product.name)},${quantity},${quantity * product.price}`
		}),
	)
	return `${["tanggal,produk,jumlah,pendapatan", ...rows].join("\r\n")}\r\n`
}
