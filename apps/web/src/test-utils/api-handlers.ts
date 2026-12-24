import { HttpResponse, http } from "msw"
import {
	AREA_COMPARISON,
	AREA_SUMMARIES,
	KIARACONDONG_DETAIL,
	MAP_AREAS,
	MAP_POINTS,
} from "./api-fixtures.ts"

export const MAP_ETAG = '"map-v1"'
export const REQUEST_ID = "0b7f6c1e-3f55-4a35-9d57-5a1a4e6c9b21"

type ProblemOptions = {
	status: number
	code: string
	detail?: string
	errors?: { location: string; code: string; detail: string }[]
	requestId?: string | null
}

export function problemResponse(options: ProblemOptions): Response {
	const body = {
		type: "about:blank",
		title: "Masalah",
		status: options.status,
		detail: options.detail ?? "Rincian dari server.",
		code: options.code,
		requestId: options.requestId === undefined ? REQUEST_ID : options.requestId,
		errors: options.errors,
	}
	return new HttpResponse(JSON.stringify(body), {
		status: options.status,
		headers: { "Content-Type": "application/problem+json" },
	})
}

export function geoJsonResponse(body: unknown, headers: Record<string, string> = {}): Response {
	return new HttpResponse(JSON.stringify(body), {
		status: 200,
		headers: { "Content-Type": "application/geo+json", ETag: MAP_ETAG, ...headers },
	})
}

export const apiHandlers = [
	http.get("/api/areas", () => HttpResponse.json({ data: AREA_SUMMARIES })),
	http.get("/api/areas/compare", () => HttpResponse.json({ data: AREA_COMPARISON })),
	http.get("/api/areas/:id", () => HttpResponse.json({ data: KIARACONDONG_DETAIL })),
	http.get("/api/map/points", () => geoJsonResponse(MAP_POINTS)),
	http.get("/api/map/areas", () => geoJsonResponse(MAP_AREAS)),
	http.get("/api/health", () => HttpResponse.json({ status: "ok" })),
	http.post("/api/auth/activity", () => new HttpResponse(null, { status: 204 })),
	http.get("/api/approvals", () => HttpResponse.json({ data: [] })),
	http.get("/api/watchlist", () => HttpResponse.json({ data: [] })),
	http.get("/api/auth/me", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
]
