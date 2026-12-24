import type { ScoreRamp } from "@web/components/ui"
import type { PetaMode } from "./modes.ts"

export type LegendCopy = {
	readonly title: string
	readonly low: string
	readonly high: string
}

export const LEGEND_COPY: Readonly<Record<PetaMode, LegendCopy>> = {
	kopi: { title: "Skor kedai kopi", low: "Peringkat bawah", high: "Peringkat atas" },
	makan: { title: "Skor warung makan", low: "Peringkat bawah", high: "Peringkat atas" },
	sebaran: { title: "Kepadatan usaha F&B", low: "Paling jarang", high: "Paling padat" },
}

export const LEGEND_RAMPS = [0, 1, 2, 3, 4] as const satisfies readonly ScoreRamp[]

export const LEGEND_LABEL = "Keterangan warna peta"
