import type { components } from "@web/libs/api/schema.d.ts"

type Menu = components["schemas"]["MenuItemResponse"]
type Sale = components["schemas"]["SaleResponse"]
type Preview = components["schemas"]["ImportPreviewResponse"]
type Approval = components["schemas"]["ApprovalResponse"]

const STAMP = "2026-12-20T03:00:00Z"

export function menuItem(changes: Partial<Menu> = {}): Menu {
	return {
		id: "menu-1",
		name: "Es Kopi Susu",
		category: "minuman",
		price: 22000,
		cost: 8500,
		stock: 4,
		shelfLifeDays: 1,
		unit: "gelas",
		salesCount: 30,
		dailySales: 38,
		createdAt: STAMP,
		updatedAt: STAMP,
		...changes,
	}
}

export function sale(changes: Partial<Sale> = {}): Sale {
	return {
		id: "sale-1",
		date: "2026-12-16",
		menuItemId: "menu-1",
		productName: "Es Kopi Susu",
		quantity: 41,
		revenue: 902000,
		createdAt: STAMP,
		...changes,
	}
}

export function pageOf<T>(data: T[], changes: Record<string, unknown> = {}) {
	return {
		data,
		meta: {
			page: 1,
			pageSize: 10,
			totalPages: 1,
			totalItems: data.length,
			isTotalExact: true,
			hasNext: false,
			...changes,
		},
	}
}

export const IMPORT_PREVIEW: Preview = {
	token: "token-1",
	expiresAt: STAMP,
	summary: { total: 3, valid: 1, invalid: 1, duplicate: 1 },
	rows: [
		{
			line: 2,
			date: "2026-12-16",
			productName: "Es Kopi Susu",
			quantity: 5,
			revenue: 110000,
			status: "valid",
			reason: null,
		},
		{
			line: 3,
			date: null,
			productName: "",
			quantity: null,
			revenue: null,
			status: "invalid",
			reason: "Tanggal belum diisi",
		},
		{
			line: 4,
			date: "2026-12-16",
			productName: "Es Kopi Susu",
			quantity: 5,
			revenue: 110000,
			status: "duplicate",
			reason: "Sama persis dengan baris 2 di file ini",
		},
	],
}

export const REMOVAL_APPROVAL: Approval = {
	id: "approval-1",
	kind: "delete_duplicate_sales",
	status: "pending",
	title: "Hapus 2 baris penjualan ganda",
	description: "Satu baris dari tiap penjualan tetap disimpan",
	details: [{ label: "16 Des, Seblak", value: "27 terjual" }],
	requestedAt: STAMP,
}
