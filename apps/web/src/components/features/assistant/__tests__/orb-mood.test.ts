import { describe, expect, it } from "vitest"
import { assistantStore } from "../assistant-store.ts"
import { orbMood } from "../orb-mood.ts"
import { answered, turnWith } from "./turn-samples.ts"

const calm = assistantStore.get()

describe("orbMood", () => {
	it("diam, lalu mendengarkan saat kotak tulis difokus", () => {
		expect(orbMood(calm)).toBe("idle")
		expect(orbMood({ ...calm, listening: true })).toBe("listening")
	})

	it("berpikir lalu menulis selama menjawab", () => {
		expect(orbMood({ ...calm, listening: true, turns: [turnWith({})] })).toBe("thinking")
		expect(orbMood({ ...calm, turns: [answered({ shownWords: 2 })] })).toBe("streaming")
	})

	it("senang setelah selesai dan sedih hanya saat benar-benar gagal", () => {
		expect(orbMood({ ...calm, celebrating: true, turns: [answered()] })).toBe("done")
		const failed = turnWith({ running: false, failure: "putus" })
		expect(orbMood({ ...calm, turns: [failed] })).toBe("error")
		expect(orbMood({ ...calm, turns: [{ ...failed, stopped: true }] })).toBe("idle")
	})
})
