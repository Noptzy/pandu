import { QueryClient } from "@tanstack/react-query"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { describe, expect, it } from "vitest"
import { authKeys } from "../keys.ts"
import { markOnboarded } from "../mark-onboarded.ts"

describe("markOnboarded", () => {
	it("flips onboarded and takes the saved business name in the cached session", () => {
		const client = new QueryClient()
		client.setQueryData(authKeys.session, FRESH_SESSION)
		markOnboarded(client, { ...SAVED_BUSINESS, name: "Kopi Baru" })
		expect(client.getQueryData(authKeys.session)).toEqual({
			...ONBOARDED_SESSION,
			business: { id: FRESH_SESSION.business.id, name: "Kopi Baru" },
		})
	})

	it("leaves a missing session missing", () => {
		const client = new QueryClient()
		markOnboarded(client, SAVED_BUSINESS)
		expect(client.getQueryData(authKeys.session)).toBeUndefined()
	})

	it("leaves a signed out session as null", () => {
		const client = new QueryClient()
		client.setQueryData(authKeys.session, null)
		markOnboarded(client, SAVED_BUSINESS)
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("keeps the user untouched", () => {
		const client = new QueryClient()
		client.setQueryData(authKeys.session, FRESH_SESSION)
		markOnboarded(client, SAVED_BUSINESS)
		expect(client.getQueryData<typeof FRESH_SESSION>(authKeys.session)?.user).toEqual(
			FRESH_SESSION.user,
		)
	})
})
