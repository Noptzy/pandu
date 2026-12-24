export type KitchenRow = {
	readonly name: string
	readonly daily: string
	readonly stock: string
	readonly plan: string
	readonly isMade: boolean
}

export const KITCHEN_ROWS: readonly KitchenRow[] = [
	{ name: "Rice Bowl Ayam", daily: "32", stock: "6", plan: "31 porsi", isMade: true },
	{ name: "Seblak", daily: "26", stock: "Habis", plan: "30 porsi", isMade: true },
	{ name: "Pisang Goreng Keju", daily: "17", stock: "2", plan: "18 porsi", isMade: true },
	{ name: "Dimsum Ayam", daily: "18", stock: "46", plan: "Tidak dibuat", isMade: false },
]
