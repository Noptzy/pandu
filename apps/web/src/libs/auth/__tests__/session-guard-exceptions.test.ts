import { isRedirect } from "@tanstack/react-router"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { describe, expect, it } from "vitest"
import { allowsSignedIn, requireSession } from "../session-guard.ts"

setupApiServer()

function at(href: string) {
	return { pathname: href.split(/[?#]/)[0] ?? href, href }
}

async function redirectOf(run: () => Promise<unknown>) {
	const error = await run().then(
		() => null,
		(thrown: unknown) => thrown,
	)
	if (!isRedirect(error)) throw new Error("expected a redirect")
	return error.options
}

describe("requireSession for a welcome retake", () => {
	it("lets an onboarded user answer the welcome questions again on request", async () => {
		mockSession(ONBOARDED_SESSION)
		const location = at("/sambutan?ulang=ya")
		expect(await requireSession(createTestQueryClient(), location)).toEqual(ONBOARDED_SESSION)
	})

	it.each(["/sambutan?ulang=tidak", "/sambutan?ulang"])(
		"still sends an onboarded user away from %s",
		async (href) => {
			mockSession(ONBOARDED_SESSION)
			const options = await redirectOf(() => requireSession(createTestQueryClient(), at(href)))
			expect(options).toMatchObject({ to: "/app/chat" })
		},
	)

	it("keeps a new user on the welcome screen even with the retake flag", async () => {
		mockSession(FRESH_SESSION)
		const location = at("/sambutan?ulang=ya")
		expect(await requireSession(createTestQueryClient(), location)).toEqual(FRESH_SESSION)
	})
})

describe("allowsSignedIn", () => {
	it.each(["/atur-ulang-kata-sandi", "/atur-ulang-kata-sandi/", "/Atur-Ulang-Kata-Sandi"])(
		"keeps %s open to a signed in user so the emailed link works",
		(path) => {
			expect(allowsSignedIn(path)).toBe(true)
		},
	)

	it.each(["/masuk", "/daftar", "/lupa-kata-sandi", "/atur-ulang-kata-sandi-lain"])(
		"keeps sending a signed in user away from %s",
		(path) => {
			expect(allowsSignedIn(path)).toBe(false)
		},
	)
})
