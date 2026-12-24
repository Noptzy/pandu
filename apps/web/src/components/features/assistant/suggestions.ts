const COMPARE = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi"
const SHOW_MAP = "Tunjukkan peta skor kedai kopi di Bandung"
const FEWEST = "Cari 3 area warung makan dengan pesaing paling sedikit"
const PRODUCTION = "Susun produksi besok"

export function mapSuggestions(topArea: string | null): readonly string[] {
	return [COMPARE, FEWEST, `Kenapa ${topArea ?? "kecamatan teratas"} skornya paling tinggi?`]
}

export function dashboardSuggestions(sellsAlready: boolean): readonly string[] {
	return [COMPARE, SHOW_MAP, sellsAlready ? PRODUCTION : FEWEST]
}
