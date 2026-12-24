import type { MethodProfile } from "@web/components/features/area"
import type { AreaMode } from "@web/components/features/map"
import type { AreaProfile } from "@web/libs/api"

export const PETA_MODES = ["kopi", "makan", "sebaran"] as const satisfies readonly AreaMode[]

export type PetaMode = AreaMode

export const DEFAULT_MODE: PetaMode = "kopi"

export const MODE_PROFILE: Readonly<Record<PetaMode, AreaProfile>> = {
	kopi: "coffee",
	makan: "eatery",
	sebaran: "coffee",
}

export const PROFILE_AREA: Readonly<Record<MethodProfile, AreaProfile>> = {
	kopi: "coffee",
	makan: "eatery",
}

export type ModeCopy = {
	readonly label: string
	readonly listTitle: string
	readonly listSubtitle: string
	readonly valueCaption: string | null
}

export const MODE_COPY: Readonly<Record<PetaMode, ModeCopy>> = {
	kopi: {
		label: "Skor kedai kopi",
		listTitle: "Peringkat untuk kedai kopi",
		listSubtitle: "Skor 0 sampai 100",
		valueCaption: null,
	},
	makan: {
		label: "Skor warung makan",
		listTitle: "Peringkat untuk warung makan",
		listSubtitle: "Skor 0 sampai 100",
		valueCaption: null,
	},
	sebaran: {
		label: "Kepadatan F&B",
		listTitle: "Kecamatan terpadat usaha F&B",
		listSubtitle: "Titik per km²",
		valueCaption: "titik usaha per km²",
	},
}

export const MODE_ITEMS = PETA_MODES.map((mode) => ({ id: mode, label: MODE_COPY[mode].label }))

export function findMode(id: string): PetaMode | undefined {
	return PETA_MODES.find((mode) => mode === id)
}

export const LEFT_PANEL_TITLE = "Daftar kecamatan"
