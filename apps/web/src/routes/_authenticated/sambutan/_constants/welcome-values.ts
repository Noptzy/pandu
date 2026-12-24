export const STAGE = { fresh: "baru", running: "jalan", branch: "cabang" } as const

export const FNB_TYPE = {
	coffee: "kopi",
	eatery: "makan",
	drink: "minuman",
	bakery: "roti",
	snack: "camilan",
	online: "online",
} as const

export const CUSTOMER = {
	student: "mahasiswa",
	office: "pekerja_kantor",
	family: "keluarga",
	tourist: "wisatawan",
} as const

export const PRICE_RANGE = { economy: "ekonomis", middle: "menengah", premium: "premium" } as const

export const ANSWER_FIELD = {
	stage: "stage",
	areaId: "areaId",
	fnbType: "fnbType",
	customers: "customers",
	priceRange: "priceRange",
} as const

export const WELCOME_STEP = { stage: 0, type: 1, customers: 2, summary: 3 } as const

export type Stage = (typeof STAGE)[keyof typeof STAGE]
export type FnbType = (typeof FNB_TYPE)[keyof typeof FNB_TYPE]
export type Customer = (typeof CUSTOMER)[keyof typeof CUSTOMER]
export type PriceRange = (typeof PRICE_RANGE)[keyof typeof PRICE_RANGE]
export type AnswerField = (typeof ANSWER_FIELD)[keyof typeof ANSWER_FIELD]

export type WelcomeAnswers = {
	stage: Stage | null
	areaId: number | null
	fnbType: FnbType | null
	customers: readonly Customer[]
	priceRange: PriceRange
}

export const AREA_COUNT = 30
export const QUESTION_COUNT = 3

export const EMPTY_ANSWERS: WelcomeAnswers = {
	stage: null,
	areaId: null,
	fnbType: null,
	customers: [],
	priceRange: PRICE_RANGE.middle,
}

export const DEFAULT_ANSWERS: WelcomeAnswers = {
	stage: STAGE.fresh,
	areaId: null,
	fnbType: FNB_TYPE.coffee,
	customers: [],
	priceRange: PRICE_RANGE.middle,
}
