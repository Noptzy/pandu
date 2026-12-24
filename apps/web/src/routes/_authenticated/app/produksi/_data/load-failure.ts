import { ApiError, NetworkError } from "@web/libs/api"

export type LoadFailure = { text: string; helpCode: string | null }

const OFFLINE = "Koneksi ke server terputus. Data kamu aman, coba lagi sebentar."
const BROKEN = "Ada yang salah di sistem kami. Data kamu aman, coba lagi sebentar."

export function describeFailure(error: unknown): LoadFailure {
	if (error instanceof NetworkError) return { text: OFFLINE, helpCode: null }
	return { text: BROKEN, helpCode: error instanceof ApiError ? error.requestId : null }
}
