import { describe, expect, it } from "vitest"
import * as barrel from "../index.ts"
import {
	AREA_PROFILE,
	api,
	queryKeys,
	toFieldMessages,
	toUserMessage,
	unwrap,
	unwrapBody,
	unwrapList,
} from "../index.ts"

describe("api barrel", () => {
	it("exposes the client, errors, unwrap trio, messages and queries and nothing more", () => {
		expect(Object.keys(barrel).sort()).toEqual(
			[
				"AREA_PROFILE",
				"ApiError",
				"MAX_RETRIES",
				"NETWORK_REASON",
				"NetworkError",
				"REQUEST_TIMEOUT_MS",
				"STALE_TIME",
				"USER_MESSAGES",
				"api",
				"approvalListQueryOptions",
				"areaCompareQueryOptions",
				"conversationListQueryOptions",
				"conversationQueryOptions",
				"decideApproval",
				"useApproveNow",
				"areaDetailQueryOptions",
				"areaListQueryOptions",
				"mapAreasQueryOptions",
				"mapPointsQueryOptions",
				"queryKeys",
				"shouldRetry",
				"toFieldMessages",
				"toUserMessage",
				"unwrap",
				"unwrapBody",
				"unwrapList",
				"unwrapPage",
				"useDecideApproval",
				"useRequestKey",
				"waitText",
				"watchlistQueryOptions",
				"withDeadline",
			].sort(),
		)
	})

	it("exposes real values, not undefined placeholders", () => {
		for (const method of [api.GET, api.POST, api.PUT, api.DELETE]) {
			expect(method).toBeTypeOf("function")
		}
		expect(queryKeys.areas.list).toBeTypeOf("function")
		expect(AREA_PROFILE.coffee).toBe("coffee")
		for (const fn of [unwrap, unwrapList, unwrapBody, toUserMessage, toFieldMessages]) {
			expect(fn).toBeTypeOf("function")
		}
	})
})
