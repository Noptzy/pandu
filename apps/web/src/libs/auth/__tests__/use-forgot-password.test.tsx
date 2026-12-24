import { act, renderHook } from "@testing-library/react"
import { NetworkError } from "@web/libs/api"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockNetworkFailure, mockRateLimit, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { describe, expect, it } from "vitest"
import { useForgotPassword } from "../use-forgot-password.ts"

setupApiServer()

const PATH = "/api/auth/forgot-password"
const INPUT = { email: "rani@kopisenja.id" }

function mount() {
	return renderHook(() => useForgotPassword(), {
		wrapper: queryWrapper(createTestQueryClient()),
	})
}

describe("useForgotPassword", () => {
	it("posts the email once and resolves on 202", async () => {
		const seen = recordBodies("post", PATH, () =>
			HttpResponse.json({ data: { accepted: true } }, { status: 202 }),
		)
		const { result } = mount()
		await act(() => result.current.mutateAsync(INPUT))
		expect(seen.bodies).toEqual([INPUT])
	})

	it("fails with the Retry-After of a 429", async () => {
		mockRateLimit(PATH, 90)
		const { result } = mount()
		await act(async () => {
			await expect(result.current.mutateAsync(INPUT)).rejects.toMatchObject({
				status: 429,
				retryAfter: 90,
			})
		})
	})

	it("fails when the network is down", async () => {
		mockNetworkFailure("post", PATH)
		const { result } = mount()
		await act(async () => {
			await expect(result.current.mutateAsync(INPUT)).rejects.toBeInstanceOf(NetworkError)
		})
	})
})
