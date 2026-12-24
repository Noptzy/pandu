import type { SessionData } from "@web/libs/api"
import { HttpResponse, http } from "msw"
import { problemResponse } from "./api-handlers.ts"
import { apiServer } from "./api-server.ts"

type Field = { location: string; code: string; detail?: string }

export function mockSession(session: SessionData | null): void {
	apiServer.use(
		http.get("/api/auth/me", () =>
			session
				? HttpResponse.json({ data: session })
				: problemResponse({ status: 401, code: "UNAUTHORIZED" }),
		),
	)
}

type Mutation = "post" | "put" | "delete"

export function mockFieldErrors(
	method: Mutation,
	path: string,
	status: number,
	code: string,
	errors: Field[],
): void {
	apiServer.use(
		http[method](path, () =>
			problemResponse({
				status,
				code,
				errors: errors.map((error) => ({ detail: "Rincian dari server.", ...error })),
			}),
		),
	)
}

export function mockRateLimit(path: string, retryAfter: number, method: Mutation = "post"): void {
	apiServer.use(
		http[method](path, () => {
			const response = problemResponse({ status: 429, code: "TOO_MANY_REQUESTS" })
			response.headers.set("Retry-After", String(retryAfter))
			return response
		}),
	)
}

export function mockNetworkFailure(method: Mutation | "get", path: string): void {
	apiServer.use(http[method](path, () => HttpResponse.error()))
}

export function mockServerError(method: Mutation | "get", path: string): void {
	apiServer.use(http[method](path, () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })))
}

export function recordBodies(
	method: Mutation,
	path: string,
	respond: () => Response,
): { bodies: unknown[]; headers: Headers[] } {
	const seen: { bodies: unknown[]; headers: Headers[] } = { bodies: [], headers: [] }
	apiServer.use(
		http[method](path, async ({ request }) => {
			seen.headers.push(request.headers)
			seen.bodies.push(await request.json().catch(() => null))
			return respond()
		}),
	)
	return seen
}
