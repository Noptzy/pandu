export const MAX_IMPORT_BYTES = 2 * 1024 * 1024
export const IMPORT_EXTENSIONS = [".csv", ".xlsx"] as const

const CHUNK = 0x8000

export const UNREADABLE_FILE = "File tidak bisa dibaca. Simpan ulang sebagai .xlsx atau CSV."

export function importFileProblem(file: { name: string; size: number }): string | null {
	const name = file.name.toLowerCase()
	if (!IMPORT_EXTENSIONS.some((extension) => name.endsWith(extension))) {
		return "Pakai file CSV atau Excel (.xlsx)."
	}
	if (file.size === 0) return "File ini tidak berisi penjualan."
	if (file.size > MAX_IMPORT_BYTES) return "File terlalu besar. Maksimal 2 MB."
	return null
}

export async function toBase64(file: Blob): Promise<string> {
	const bytes = new Uint8Array(await file.arrayBuffer())
	let binary = ""
	for (let start = 0; start < bytes.length; start += CHUNK) {
		binary += String.fromCharCode(...bytes.subarray(start, start + CHUNK))
	}
	return btoa(binary)
}
