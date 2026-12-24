export type CreditSegment = {
	readonly text: string
	readonly href?: string
}

export const FOOTER_TAGLINE =
	"Platform Analisis Navigasi Dukungan Keputusan UMKM, Kota Bandung 2026"

export const MAP_CREDIT_SEGMENTS: readonly CreditSegment[] = [
	{ text: "Data peta © kontributor " },
	{ text: "OpenStreetMap", href: "https://www.openstreetmap.org/copyright" },
	{ text: " (ODbL), " },
	{ text: "Overture Maps Foundation", href: "https://overturemaps.org" },
	{ text: " (CDLA-Permissive-2.0). Peta dasar dari " },
	{ text: "OpenFreeMap", href: "https://openfreemap.org" },
	{ text: "." },
]
