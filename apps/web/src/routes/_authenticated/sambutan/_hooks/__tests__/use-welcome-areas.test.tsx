import { waitFor } from "@testing-library/react"
import {
	chooseFnbType,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { useWelcomeAreas } from "../use-welcome-areas.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
	mockThirtyAreas()
})

describe("useWelcomeAreas", { timeout: 20_000 }, () => {
	it("loads the coffee ranking before any kind of business is chosen", async () => {
		const profiles: (string | null)[] = []
		apiServer.use(
			http.get("/api/areas", ({ request }) => {
				profiles.push(new URL(request.url).searchParams.get("profile"))
				return HttpResponse.json({ data: [] })
			}),
		)
		const hook = await mountHook(useWelcomeAreas)
		await waitFor(() => expect(hook.value().isSuccess).toBe(true))
		expect(profiles).toEqual(["coffee"])
	})

	it("switches to the eatery ranking for a food business", async () => {
		const hook = await mountHook(useWelcomeAreas)
		await waitFor(() => expect(hook.value().data).toHaveLength(30))
		act(() => chooseFnbType("makan"))
		await waitFor(() => expect(hook.value().data?.[0]?.name).toBeDefined())
		await waitFor(() =>
			expect(hook.queryClient.getQueryData(["areas", "list", "eatery"])).toHaveLength(30),
		)
	})

	it("reports a failure instead of an empty ranking", async () => {
		apiServer.use(http.get("/api/areas", () => HttpResponse.error()))
		const hook = await mountHook(useWelcomeAreas, createTestQueryClient())
		await waitFor(() => expect(hook.value().isError).toBe(true))
		expect(hook.value().data).toBeUndefined()
	})
})
