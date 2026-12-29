export type KitchenRow = {
	readonly name: string
	readonly photo: string
	readonly daily: string
	readonly stock: string
	readonly plan: string
	readonly isMade: boolean
}

export const KITCHEN_ROWS: readonly KitchenRow[] = [
	{
		name: "Rice Bowl Ayam",
		photo: "/menu/rice-bowl-ayam.webp",
		daily: "32",
		stock: "6",
		plan: "31 porsi",
		isMade: true,
	},
	{
		name: "Seblak",
		photo: "/menu/seblak.webp",
		daily: "26",
		stock: "Habis",
		plan: "30 porsi",
		isMade: true,
	},
	{
		name: "Pisang Goreng Keju",
		photo: "/menu/pisang-goreng.webp",
		daily: "17",
		stock: "2",
		plan: "18 porsi",
		isMade: true,
	},
	{
		name: "Dimsum Ayam",
		photo: "/menu/dimsum.webp",
		daily: "18",
		stock: "46",
		plan: "Tidak dibuat",
		isMade: false,
	},
]
