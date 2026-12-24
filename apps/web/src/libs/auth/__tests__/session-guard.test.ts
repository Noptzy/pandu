import { isRedirect } from "@tanstack/react-router"
import { ApiError, NetworkError } from "@web/libs/api"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, mockSession } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { describe, expect, it } from "vitest"
import { readSession, redirectIfSignedIn, requireSession } from "../session-guard.ts"

setupApiServer()

async function thrownBy(run: () => Promise<unknown>): Promise<unknown> {
	try {
		await run()
	} catch (error) {
		return error
	}
	return null
}

function at(href: string) {
	return { pathname: href.split(/[?#]/)[0] ?? href, href }
}

async function redirectOf(run: () => Promise<unknown>) {
	const error = await thrownBy(run)
	if (!isRedirect(error)) throw new Error("expected a redirect")
	return error.options
}

describe("readSession", () => {
	it("returns the session and caches it so a second read makes no request", async () => {
		mockSession(ONBOARDED_SESSION)
		const client = createTestQueryClient()
		expect(await readSession(client)).toEqual(ONBOARDED_SESSION)
		mockSession(null)
		expect(await readSession(client)).toEqual(ONBOARDED_SESSION)
	})

	it("returns null for a guest", async () => {
		mockSession(null)
		expect(await readSession(createTestQueryClient())).toBeNull()
	})
})

describe("requireSession", () => {
	it("sends a guest to /masuk and remembers the page with its search", async () => {
		mockSession(null)
		const options = await redirectOf(() =>
			requireSession(createTestQueryClient(), at("/app/peta?kecamatan=15")),
		)
		expect(options).toMatchObject({ to: "/masuk", search: { redirect: "/app/peta?kecamatan=15" } })
	})

	it("drops a hostile return path instead of remembering it", async () => {
		mockSession(null)
		const options = await redirectOf(() =>
			requireSession(createTestQueryClient(), at("//evil.com")),
		)
		expect(options).toMatchObject({ to: "/masuk", search: { redirect: undefined } })
	})

	it("sends a new user who is not on the welcome screen to /sambutan", async () => {
		mockSession(FRESH_SESSION)
		const options = await redirectOf(() => requireSession(createTestQueryClient(), at("/app/chat")))
		expect(options).toMatchObject({ to: "/sambutan" })
	})

	it.each(["/sambutan", "/sambutan/"])("lets a new user stay on %s", async (path) => {
		mockSession(FRESH_SESSION)
		expect(await requireSession(createTestQueryClient(), at(path))).toEqual(FRESH_SESSION)
	})

	it("sends an onboarded user away from /sambutan to the dashboard", async () => {
		mockSession(ONBOARDED_SESSION)
		const options = await redirectOf(() => requireSession(createTestQueryClient(), at("/sambutan")))
		expect(options).toMatchObject({ to: "/app/chat" })
	})

	it("lets an onboarded user open any dashboard page", async () => {
		mockSession(ONBOARDED_SESSION)
		expect(await requireSession(createTestQueryClient(), at("/app/produksi"))).toEqual(
			ONBOARDED_SESSION,
		)
	})

	it("is not fooled by a path that only starts like the welcome screen", async () => {
		mockSession(FRESH_SESSION)
		const options = await redirectOf(() =>
			requireSession(createTestQueryClient(), at("/sambutan-lain")),
		)
		expect(options).toMatchObject({ to: "/sambutan" })
	})

	it.each(["/Sambutan", "/SAMBUTAN/", "/s%61mbutan"])(
		"lets a new user stay on the welcome screen written as %s",
		async (path) => {
			mockSession(FRESH_SESSION)
			expect(await requireSession(createTestQueryClient(), at(path))).toEqual(FRESH_SESSION)
		},
	)

	it("sends an onboarded user away from the welcome screen whatever the letter case", async () => {
		mockSession(ONBOARDED_SESSION)
		const options = await redirectOf(() => requireSession(createTestQueryClient(), at("/SAMBUTAN")))
		expect(options).toMatchObject({ to: "/app/chat" })
	})

	it("lets a network failure through as an error, not as a redirect", async () => {
		mockNetworkFailure("get", "/api/auth/me")
		const error = await thrownBy(() => requireSession(createTestQueryClient(), at("/app/chat")))
		expect(error).toBeInstanceOf(NetworkError)
		expect(isRedirect(error)).toBe(false)
	})

	it("lets a 500 through as an error, not as a redirect to login", async () => {
		mockServerError("get", "/api/auth/me")
		const error = await thrownBy(() => requireSession(createTestQueryClient(), at("/app/chat")))
		expect(error).toBeInstanceOf(ApiError)
		expect(isRedirect(error)).toBe(false)
	})
})

describe("redirectIfSignedIn", () => {
	it("lets a guest through", async () => {
		mockSession(null)
		await expect(redirectIfSignedIn(createTestQueryClient(), null)).resolves.toBeUndefined()
	})

	it("sends a signed in user to the dashboard", async () => {
		mockSession(ONBOARDED_SESSION)
		expect(await redirectOf(() => redirectIfSignedIn(createTestQueryClient(), null))).toMatchObject(
			{
				href: "/app/chat",
			},
		)
	})

	it("sends a signed in user to the page they asked for", async () => {
		mockSession(ONBOARDED_SESSION)
		const options = await redirectOf(() =>
			redirectIfSignedIn(createTestQueryClient(), "/app/peta?x=1"),
		)
		expect(options).toMatchObject({ href: "/app/peta?x=1" })
	})

	it("sends a user who has not answered the welcome questions to /sambutan", async () => {
		mockSession(FRESH_SESSION)
		const options = await redirectOf(() => redirectIfSignedIn(createTestQueryClient(), "/app/peta"))
		expect(options).toMatchObject({ href: "/sambutan" })
	})

	it.each(["//evil.com", "https://evil.com", "javascript:alert(1)", "/\\evil.com", 42, undefined])(
		"ignores the hostile redirect %s",
		async (hostile) => {
			mockSession(ONBOARDED_SESSION)
			const options = await redirectOf(() => redirectIfSignedIn(createTestQueryClient(), hostile))
			expect(options).toMatchObject({ href: "/app/chat" })
		},
	)

	it("shows the public page when the session check fails", async () => {
		mockNetworkFailure("get", "/api/auth/me")
		await expect(redirectIfSignedIn(createTestQueryClient(), null)).resolves.toBeUndefined()
		mockServerError("get", "/api/auth/me")
		await expect(redirectIfSignedIn(createTestQueryClient(), null)).resolves.toBeUndefined()
	})
})
