import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { afterEach, describe, expect, it, vi } from "vitest"
import { authKeys } from "../keys.ts"
import { createSessionExpiry, SESSION_EXPIRED_TOAST } from "../session-expiry.ts"
import { knownUserId, startSession } from "../session-state.ts"

afterEach(() => clearToasts())

function unauthorized(status = 401) {
	return new ApiError({ status, code: "UNAUTHORIZED", requestId: null, errors: [] })
}

type Where = { href?: string; pathname?: string; inApp?: boolean }

function setup(where: Where = {}, signedIn = true) {
	const href = where.href ?? "/app/produksi?menu=1"
	const pathname = where.pathname ?? "/app/produksi"
	const client = createTestQueryClient()
	if (signedIn) startSession(client, ONBOARDED_SESSION)
	client.setQueryData(["menu", "list"], [1, 2, 3])
	const toLogin = vi.fn()
	const reload = vi.fn()
	const expiry = createSessionExpiry(client, () => ({
		location: () => ({ pathname, href }),
		inApp: () => where.inApp ?? true,
		toLogin,
		reload,
	}))
	return { client, toLogin, reload, expiry }
}

describe("createSessionExpiry.onError", () => {
	it("empties the session and every cached query, says so, and sends the user to /masuk", () => {
		const { client, toLogin, expiry } = setup()
		expiry.onError(unauthorized(), ["menu", "save"])
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(client.getQueryData(["menu", "list"])).toBeUndefined()
		expect(toLogin).toHaveBeenCalledExactlyOnceWith("/app/produksi?menu=1")
		expect(toastStore.get().items).toMatchObject([SESSION_EXPIRED_TOAST])
		expect(knownUserId(client)).toBeUndefined()
	})

	it("acts once when many requests fail together", () => {
		const { toLogin, expiry } = setup()
		for (let index = 0; index < 5; index += 1) expiry.onError(unauthorized(), ["menu", index])
		expect(toLogin).toHaveBeenCalledTimes(1)
		expect(toastStore.get().items).toHaveLength(1)
	})

	it.each([
		["login", authKeys.login],
		["register", authKeys.register],
		["logout", authKeys.logout],
		["the session itself", authKeys.session],
	])("ignores a 401 from %s because there it is a normal answer", (_name, key) => {
		const { client, toLogin, expiry } = setup()
		expiry.onError(unauthorized(), key)
		expect(toLogin).not.toHaveBeenCalled()
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		expect(client.getQueryData(["menu", "list"])).toEqual([1, 2, 3])
		expect(toastStore.get().items).toHaveLength(0)
	})

	it.each([
		["a 500", new ApiError({ status: 500, code: "INTERNAL_ERROR", requestId: null, errors: [] })],
		["a 403", new ApiError({ status: 403, code: "FORBIDDEN", requestId: null, errors: [] })],
		["a 404", new ApiError({ status: 404, code: "NOT_FOUND", requestId: null, errors: [] })],
		["a network error", new NetworkError(NETWORK_REASON.network)],
		["a plain error", new Error("boom")],
		["null", null],
		["a string", "401"],
	])("ignores %s", (_name, error) => {
		const { client, toLogin, expiry } = setup()
		expiry.onError(error, ["menu", "list"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("treats a missing query key like a non auth one", () => {
		const { toLogin, expiry } = setup()
		expiry.onError(unauthorized(), undefined)
		expect(toLogin).toHaveBeenCalledTimes(1)
	})

	it("leaves a visitor on a public page alone when the session was never loaded", () => {
		const { client, toLogin, expiry } = setup(
			{ pathname: "/peta", href: "/peta", inApp: false },
			false,
		)
		expiry.onError(unauthorized(), ["areas", "list"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items).toHaveLength(0)
		expect(client.getQueryData(["menu", "list"])).toEqual([1, 2, 3])
		expect(client.getQueryData(authKeys.session)).toBeUndefined()
	})

	it("leaves a visitor alone when the session is already known to be empty", () => {
		const { client, toLogin, expiry } = setup({ pathname: "/", href: "/", inApp: false }, false)
		client.setQueryData(authKeys.session, null)
		expiry.onError(unauthorized(), ["areas", "list"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("expires a session that was evicted while the user is still inside the app", () => {
		const { client, toLogin, expiry } = setup({}, false)
		expiry.onError(unauthorized(), ["business"])
		expect(toLogin).toHaveBeenCalledWith("/app/produksi?menu=1")
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("tells a signed in user on a public page their session ended, without moving them", () => {
		const { client, toLogin, expiry } = setup({ pathname: "/peta", href: "/peta", inApp: false })
		expiry.onError(unauthorized(), ["watchlist"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Sesi kamu sudah habis"])
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("does nothing visible when the user is already on the login page", () => {
		const { client, toLogin, expiry } = setup({
			href: "/masuk?redirect=%2Fapp%2Fberanda",
			pathname: "/masuk",
			inApp: false,
		})
		expiry.onError(unauthorized(), ["menu", "list"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items).toHaveLength(0)
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("recognises the login page whatever the letter case", () => {
		const { toLogin, expiry } = setup({ pathname: "/MASUK", href: "/MASUK", inApp: false })
		expiry.onError(unauthorized(), ["menu", "list"])
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("drops a hostile page address instead of remembering it", () => {
		const { toLogin, expiry } = setup({ href: "//evil.com", pathname: "//evil.com" })
		expiry.onError(unauthorized(), ["menu", "list"])
		expect(toLogin).toHaveBeenCalledWith(undefined)
	})

	it("works for a user who had not answered the welcome questions", () => {
		const client = createTestQueryClient()
		startSession(client, FRESH_SESSION)
		const toLogin = vi.fn()
		const expiry = createSessionExpiry(client, () => ({
			location: () => ({ pathname: "/sambutan", href: "/sambutan" }),
			inApp: () => true,
			toLogin,
			reload: vi.fn(),
		}))
		expiry.onError(unauthorized(), ["business"])
		expect(toLogin).toHaveBeenCalledWith("/sambutan")
	})

	it("can act again after the user signed in again", async () => {
		const { client, toLogin, expiry } = setup()
		expiry.onError(unauthorized(), ["menu", 1])
		await Promise.resolve()
		startSession(client, ONBOARDED_SESSION)
		expiry.onError(unauthorized(), ["menu", 2])
		expect(toLogin).toHaveBeenCalledTimes(2)
	})
})
