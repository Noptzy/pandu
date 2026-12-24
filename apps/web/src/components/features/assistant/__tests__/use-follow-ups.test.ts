import { renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { describe, expect, it } from "vitest"
import type { Turn } from "../assistant-turns.ts"
import type { ChatVariant } from "../chat-context.ts"
import { useFollowUps } from "../use-follow-ups.ts"
import { answered, mapOf } from "./turn-samples.ts"

setupApiServer()

const mount = (turn: Turn, variant: ChatVariant = "page") =>
	renderHook(() => useFollowUps(turn, { variant, isGuest: false }), {
		wrapper: createPetaWrapper().wrapper,
	}).result

describe("useFollowUps", () => {
	it("menyusun lanjutan dari hasil perbandingan sungguhan", async () => {
		mockCompare()
		const result = mount(answered({ map: mapOf(null, [1, 2, 3]) }))
		await waitFor(() => expect(result.current).toHaveLength(2))
		expect(result.current[0]).toMatch(/^Kenapa nilai .+ rendah\?$/)
	})

	it("tidak menawarkan lanjutan di contoh halaman depan", () => {
		expect(mount(answered({ map: mapOf(null, [1, 2]) }), "plain").current).toEqual([])
	})
})
