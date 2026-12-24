import { z } from "zod"
import type { MenuItem, MenuPayload } from "../_apis/menu.ts"
import {
	asCategory,
	asUnit,
	MENU_CATEGORIES,
	MENU_UNITS,
	type MenuCategory,
	type MenuUnit,
} from "../_constants/menu-options.ts"
import { parseWhole, wholeBetween } from "./whole-number.ts"

const MAX_RUPIAH = 1_000_000_000
const MAX_STOCK = 1_000_000
const MAX_SHELF_LIFE = 3_650

export const menuSchema = z
	.object({
		name: z
			.string()
			.refine((name) => name.trim().length >= 2, "Tulis nama menu, minimal 2 huruf")
			.refine((name) => name.trim().length <= 80, "Nama menu paling banyak 80 huruf"),
		category: z.enum(MENU_CATEGORIES),
		price: wholeBetween(1, MAX_RUPIAH, "Isi harga jual, angka saja"),
		cost: wholeBetween(1, MAX_RUPIAH, "Isi modal per porsi, angka saja dan lebih dari 0"),
		stock: wholeBetween(0, MAX_STOCK, "Isi stok, boleh 0"),
		shelfLifeDays: wholeBetween(1, MAX_SHELF_LIFE, "Isi angka, minimal 1 hari"),
		unit: z.enum(MENU_UNITS),
	})
	.superRefine((values, context) => {
		const price = parseWhole(values.price)
		const cost = parseWhole(values.cost)
		if (price === null || cost === null || cost <= price) return
		context.addIssue({
			code: "custom",
			path: ["cost"],
			message: "Modal tidak boleh lebih besar dari harga jual",
		})
	})

export const MENU_FIELDS = [
	"name",
	"category",
	"price",
	"cost",
	"stock",
	"shelfLifeDays",
	"unit",
] as const

export type MenuFormValues = {
	name: string
	category: MenuCategory
	price: string
	cost: string
	stock: string
	shelfLifeDays: string
	unit: MenuUnit
}

export function menuFormValues(item: MenuItem | null): MenuFormValues {
	return {
		name: item?.name ?? "",
		category: item ? asCategory(item.category) : "minuman",
		price: item ? String(item.price) : "",
		cost: item ? String(item.cost) : "",
		stock: item ? String(item.stock) : "",
		shelfLifeDays: item ? String(item.shelfLifeDays) : "1",
		unit: item ? asUnit(item.unit) : "porsi",
	}
}

export function toMenuPayload(values: MenuFormValues): MenuPayload {
	return {
		name: values.name.trim(),
		category: values.category,
		price: parseWhole(values.price),
		cost: parseWhole(values.cost),
		stock: parseWhole(values.stock),
		shelfLifeDays: parseWhole(values.shelfLifeDays),
		unit: values.unit,
	}
}
