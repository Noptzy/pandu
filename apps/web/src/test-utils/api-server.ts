import { setupServer } from "msw/node"
import { afterAll, afterEach, beforeAll } from "vitest"
import { apiHandlers } from "./api-handlers.ts"

export const apiServer = setupServer(...apiHandlers)

export function setupApiServer() {
	beforeAll(() => apiServer.listen({ onUnhandledFrame: "error" }))
	afterEach(() => apiServer.resetHandlers())
	afterAll(() => apiServer.close())
}
