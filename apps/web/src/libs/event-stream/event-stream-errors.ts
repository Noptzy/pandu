import { USER_MESSAGES } from "@web/libs/api"

export type EventStreamErrorKind =
	"network" | "malformed" | "auth" | "busy" | "server" | "request" | "unknown"

export const EVENT_STREAM_MESSAGES: Record<EventStreamErrorKind, string> = {
	network:
		"Koneksi terputus saat asisten menjawab. Periksa sambunganmu lalu kirim pertanyaanmu lagi.",
	malformed: "Jawaban asisten tidak bisa dibaca. Coba kirim pertanyaanmu lagi.",
	auth: USER_MESSAGES.sessionExpired,
	busy: "Asisten sedang menerima terlalu banyak permintaan. Tunggu sebentar lalu coba lagi.",
	server: "Asisten sedang bermasalah. Coba lagi sebentar lagi.",
	request: "Permintaan ke asisten tidak bisa diproses. Coba lagi.",
	unknown: "Terjadi kesalahan pada asisten. Coba lagi.",
}

export class EventStreamError extends Error {
	readonly kind: EventStreamErrorKind

	constructor(kind: EventStreamErrorKind) {
		super(EVENT_STREAM_MESSAGES[kind])
		this.name = "EventStreamError"
		this.kind = kind
	}
}

export function errorKindForStatus(status: number): EventStreamErrorKind {
	if (status === 401 || status === 403) return "auth"
	if (status === 429) return "busy"
	if (status >= 500) return "server"
	return "request"
}

export function toEventStreamError(error: unknown): EventStreamError {
	return error instanceof EventStreamError ? error : new EventStreamError("unknown")
}
