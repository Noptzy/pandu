import { renderHook } from "@testing-library/react"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { describe, expect, it } from "vitest"
import { peekDraft, stashDrafts } from "../form-drafts.ts"
import { rememberUser } from "../session-state.ts"
import { useKeepDraft, useRestoredDraft } from "../use-expiry-draft.ts"

function wrapperFor(userId: string) {
	const client = createTestQueryClient()
	rememberUser(client, userId)
	return queryWrapper(client)
}

function open(userId: string, value: string) {
	return renderHook(
		(current: string) => {
			const restored = useRestoredDraft<string>("note")
			useKeepDraft("note", () => current)
			return restored
		},
		{ wrapper: wrapperFor(userId), initialProps: value },
	)
}

describe("expiry drafts", () => {
	it("hands the latest typed value back when the form opens again", () => {
		const first = open("sari", "a")
		first.rerender("abc")
		stashDrafts("sari")
		first.unmount()

		const again = open("sari", "")

		expect(again.result.current).toBe("abc")
		expect(peekDraft("sari", "note")).toBeUndefined()
		again.unmount()
	})

	it("hands nothing to another account", () => {
		const first = open("sari", "rahasia")
		stashDrafts("sari")
		first.unmount()

		expect(open("budi", "").result.current).toBeUndefined()
	})
})
