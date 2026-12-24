import { AREA_PROFILE, type AreaProfile } from "@web/libs/api"
import {
	CUSTOMER,
	type Customer,
	FNB_TYPE,
	type FnbType,
	PRICE_RANGE,
	type PriceRange,
	STAGE,
	type Stage,
} from "./welcome-values.ts"

export const STAGE_OPTIONS = [
	{
		value: STAGE.fresh,
		label: "Baru mau buka",
		description: "Aku sedang mencari lokasi yang cocok",
	},
	{
		value: STAGE.running,
		label: "Sudah jalan",
		description: "Aku mau memantau pesaing dan mengatur produksi menu",
	},
	{
		value: STAGE.branch,
		label: "Sudah jalan, mau buka cabang",
		description: "Aku mencari lokasi untuk cabang berikutnya",
	},
] as const

export const STAGE_SUMMARY: Record<Stage, string> = {
	[STAGE.fresh]: "Baru mau buka",
	[STAGE.running]: "Sudah jalan",
	[STAGE.branch]: "Mau buka cabang",
}

export const FNB_OPTIONS = [
	{ value: FNB_TYPE.coffee, label: "Kedai kopi", profile: AREA_PROFILE.coffee },
	{ value: FNB_TYPE.eatery, label: "Warung makan", profile: AREA_PROFILE.eatery },
	{ value: FNB_TYPE.drink, label: "Minuman kekinian", profile: AREA_PROFILE.coffee },
	{ value: FNB_TYPE.bakery, label: "Roti dan kue", profile: AREA_PROFILE.eatery },
	{ value: FNB_TYPE.snack, label: "Camilan", profile: AREA_PROFILE.eatery },
	{ value: FNB_TYPE.online, label: "Dapur online", profile: AREA_PROFILE.eatery },
] as const satisfies readonly {
	value: FnbType
	label: string
	profile: AreaProfile
}[]

export const CUSTOMER_OPTIONS = [
	{ value: CUSTOMER.student, label: "Mahasiswa" },
	{ value: CUSTOMER.office, label: "Pekerja kantor" },
	{ value: CUSTOMER.family, label: "Keluarga" },
	{ value: CUSTOMER.tourist, label: "Wisatawan" },
] as const satisfies readonly { value: Customer; label: string }[]

export const PRICE_OPTIONS = [
	{ value: PRICE_RANGE.economy, label: "Ekonomis", description: "di bawah Rp15 rb" },
	{ value: PRICE_RANGE.middle, label: "Menengah", description: "Rp15 rb sampai Rp35 rb" },
	{ value: PRICE_RANGE.premium, label: "Premium", description: "di atas Rp35 rb" },
] as const satisfies readonly { value: PriceRange; label: string; description: string }[]
