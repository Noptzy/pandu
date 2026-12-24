import type { BusinessProfile, SessionData } from "@web/libs/api"

export const FRESH_SESSION: SessionData = {
	user: {
		id: "6f1d2c9e-8a47-4b5e-9c3d-2e7a41b0f5d8",
		name: "Rani Lestari",
		firstName: "Rani",
		email: "rani@kopisenja.id",
	},
	business: { id: "b3a9e0d4-17c2-4f68-8d5a-90c7e1f2a634", name: "Kopi Senja" },
	onboarded: false,
}

export const ONBOARDED_SESSION: SessionData = { ...FRESH_SESSION, onboarded: true }

export const SAVED_BUSINESS: BusinessProfile = {
	id: FRESH_SESSION.business.id,
	name: FRESH_SESSION.business.name,
	stage: "jalan",
	areaId: 15,
	fnbType: "kopi",
	customers: ["mahasiswa"],
	priceRange: "menengah",
	onboarded: true,
}
