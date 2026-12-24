import { describe, expect, it } from "vitest"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"
import { createRequestKey, type RequestKey } from "../request-key.ts"
import type { ApiResult } from "../request-types.ts"

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/

function refused(status: number, issue: string): ApiResult<string> {
	return {
		error: new ApiError({
			status,
			code: "CONFLICT",
			requestId: null,
			errors: [{ field: null, code: issue }],
		}),
	}
}

async function keyUsed(requestKey: RequestKey, answer: ApiResult<string>): Promise<string> {
	let used = ""
	const result = await requestKey.send(async (key) => {
		used = key
		return answer
	})
	expect(result).toBe(answer)
	return used
}

describe("kunci permintaan", () => {
	it("selalu UUID dan berbeda untuk tiap formulir", async () => {
		const first = await keyUsed(createRequestKey(), { data: "ok" })
		const second = await keyUsed(createRequestKey(), { data: "ok" })
		expect(first).toMatch(UUID)
		expect(second).toMatch(UUID)
		expect(first).not.toBe(second)
	})

	it("tetap sama selama hasilnya belum pasti atau isian ditolak", async () => {
		const requestKey = createRequestKey()
		const timeout = { error: new NetworkError(NETWORK_REASON.timeout) }
		const keys = [
			await keyUsed(requestKey, timeout),
			await keyUsed(requestKey, refused(409, "REQUEST_STILL_RUNNING")),
			await keyUsed(requestKey, refused(422, "NAME_REQUIRED")),
			await keyUsed(requestKey, refused(503, "")),
			await keyUsed(requestKey, { data: "ok" }),
		]
		expect(new Set(keys).size).toBe(1)
	})

	it("berganti setelah berhasil", async () => {
		const requestKey = createRequestKey()
		const saved = await keyUsed(requestKey, { data: "ok" })
		expect(await keyUsed(requestKey, { data: "ok" })).not.toBe(saved)
	})

	it("berganti setelah server menolak kunci yang sudah dipakai", async () => {
		const requestKey = createRequestKey()
		const old = await keyUsed(requestKey, refused(409, "IDEMPOTENCY_KEY_REUSED"))
		expect(await keyUsed(requestKey, { data: "ok" })).not.toBe(old)
	})
})
