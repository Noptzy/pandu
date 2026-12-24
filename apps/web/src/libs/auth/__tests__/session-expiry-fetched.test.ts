import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { afterEach, describe, expect, it, vi } from "vitest"
import { authKeys } from "../keys.ts"
import { createSessionExpiry } from "../session-expiry.ts"
import { knownUserId, startSession } from "../session-state.ts"

afterEach(() => clearToasts())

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

describe("createSessionExpiry.onSessionFetched", () => {
	it("expires a ghost session when the refetch says the visitor is nobody", () => {
		const { client, toLogin, expiry } = setup()
		expiry.onSessionFetched(null)
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(client.getQueryData(["menu", "list"])).toBeUndefined()
		expect(toLogin).toHaveBeenCalledExactlyOnceWith("/app/produksi?menu=1")
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Sesi kamu sudah habis"])
	})

	it("expires even when the session was never fetched in this tab but the user is inside the app", () => {
		const { toLogin, expiry } = setup({}, false)
		expiry.onSessionFetched(null)
		expect(toLogin).toHaveBeenCalledTimes(1)
	})

	it("never shows 'session ended' to a visitor whose session check says nobody", () => {
		const { toLogin, expiry } = setup({ pathname: "/masuk", href: "/masuk", inApp: false }, false)
		expiry.onSessionFetched(null)
		expect(toLogin).not.toHaveBeenCalled()
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("does not loop: once expired, a second empty answer does nothing more", async () => {
		const { toLogin, expiry } = setup()
		expiry.onSessionFetched(null)
		expiry.onSessionFetched(null)
		expect(toLogin).toHaveBeenCalledTimes(1)
		expect(toastStore.get().items).toHaveLength(1)
	})

	it("keeps everything when the same user is confirmed", () => {
		const { client, reload, expiry } = setup()
		expiry.onSessionFetched(ONBOARDED_SESSION)
		expect(client.getQueryData(["menu", "list"])).toEqual([1, 2, 3])
		expect(reload).not.toHaveBeenCalled()
		expect(knownUserId(client)).toBe(ONBOARDED_SESSION.user.id)
	})

	it("learns the user from the first answer without clearing anything", () => {
		const { client, reload, expiry } = setup({}, false)
		expiry.onSessionFetched(ONBOARDED_SESSION)
		expect(knownUserId(client)).toBe(ONBOARDED_SESSION.user.id)
		expect(client.getQueryData(["menu", "list"])).toEqual([1, 2, 3])
		expect(reload).not.toHaveBeenCalled()
	})

	it("drops everything cached and reloads when another person is now signed in", () => {
		const { client, reload, expiry } = setup()
		const other = {
			...ONBOARDED_SESSION,
			user: { ...ONBOARDED_SESSION.user, id: "0c9f1d62-77aa-4c0e-9b3e-6a1d2f4e8b55", name: "Budi" },
		}
		expiry.onSessionFetched(other)
		expect(client.getQueryData(["menu", "list"])).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toEqual(other)
		expect(knownUserId(client)).toBe(other.user.id)
		expect(reload).toHaveBeenCalledExactlyOnceWith("/app/chat")
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("sends the other person to the welcome questions when they have not answered them", () => {
		const { reload, expiry } = setup()
		expiry.onSessionFetched({
			...FRESH_SESSION,
			user: { ...FRESH_SESSION.user, id: "0c9f1d62-77aa-4c0e-9b3e-6a1d2f4e8b55" },
		})
		expect(reload).toHaveBeenCalledWith("/sambutan")
	})

	it.each([undefined, 42, "x", {}, { user: null }, { user: {} }, { user: { id: 7 } }])(
		"ignores an answer that is not a session: %s",
		(data) => {
			const { client, toLogin, reload, expiry } = setup()
			expiry.onSessionFetched(data)
			expect(toLogin).not.toHaveBeenCalled()
			expect(reload).not.toHaveBeenCalled()
			expect(client.getQueryData(["menu", "list"])).toEqual([1, 2, 3])
		},
	)
})
