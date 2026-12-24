import { QueryObserver } from "@tanstack/react-query"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { describe, expect, it, vi } from "vitest"
import { authKeys } from "../keys.ts"
import {
	dropOwnerData,
	endSession,
	knownUserId,
	sessionUserId,
	startSession,
} from "../session-state.ts"

function filled() {
	const client = createTestQueryClient()
	client.setQueryData(["areas", "list", "coffee"], [1])
	client.setQueryData(authKeys.business, { id: "milik-orang-lain" })
	return client
}

describe("startSession", () => {
	it("throws away everything cached for whoever was there before and keeps only the new session", () => {
		const client = filled()
		startSession(client, ONBOARDED_SESSION)
		expect(
			client
				.getQueryCache()
				.getAll()
				.map((query) => query.queryKey),
		).toEqual([authKeys.session])
		expect(client.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		expect(knownUserId(client)).toBe(ONBOARDED_SESSION.user.id)
	})

	it("also forgets mutations so a typed password cannot linger", () => {
		const client = filled()
		client.getMutationCache().build(client, { mutationKey: authKeys.login })
		startSession(client, FRESH_SESSION)
		expect(client.getMutationCache().getAll()).toHaveLength(0)
	})
})

describe("endSession", () => {
	it("empties the cache and records that nobody is signed in", () => {
		const client = filled()
		startSession(client, ONBOARDED_SESSION)
		client.setQueryData(["menu", "list"], [1])
		endSession(client)
		expect(client.getQueryData(["menu", "list"])).toBeUndefined()
		expect(client.getQueryData(authKeys.business)).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toBeNull()
		expect(knownUserId(client)).toBeUndefined()
	})

	it("is harmless on an empty client and when called twice", () => {
		const client = createTestQueryClient()
		endSession(client)
		endSession(client)
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})
})

describe("signing out while a page is still open", () => {
	it("does not refetch what is on screen and forgets it once the page is gone", async () => {
		const client = filled()
		startSession(client, ONBOARDED_SESSION)
		client.setQueryData(["menu", "list"], [1])
		const queryFn = vi.fn(() => Promise.resolve([2]))
		const observer = new QueryObserver(client, {
			queryKey: ["menu", "list"],
			queryFn,
			staleTime: Number.POSITIVE_INFINITY,
		})
		const stop = observer.subscribe(() => undefined)
		endSession(client)
		await Promise.resolve()
		expect(queryFn).not.toHaveBeenCalled()
		stop()
		dropOwnerData(client)
		expect(client.getQueryData(["menu", "list"])).toBeUndefined()
		expect(client.getQueryData(authKeys.session)).toBeNull()
	})

	it("keeps the data of someone who is still signed in", () => {
		const client = filled()
		startSession(client, ONBOARDED_SESSION)
		client.setQueryData(["menu", "list"], [1])
		dropOwnerData(client)
		expect(client.getQueryData(["menu", "list"])).toEqual([1])
	})
})

describe("sessionUserId", () => {
	it("reads the user from the cached session and is null for none", () => {
		const client = createTestQueryClient()
		expect(sessionUserId(client)).toBeNull()
		client.setQueryData(authKeys.session, null)
		expect(sessionUserId(client)).toBeNull()
		startSession(client, ONBOARDED_SESSION)
		expect(sessionUserId(client)).toBe(ONBOARDED_SESSION.user.id)
	})
})

describe("known users", () => {
	it("are tracked per client so two tabs never share an identity", () => {
		const first = createTestQueryClient()
		const second = createTestQueryClient()
		startSession(first, ONBOARDED_SESSION)
		expect(knownUserId(second)).toBeUndefined()
	})
})
