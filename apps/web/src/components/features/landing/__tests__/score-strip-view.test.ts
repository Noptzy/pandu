import { AREA_SUMMARIES, COBLONG_DETAIL } from "@web/test-utils/api-fixtures.ts"
import { SIX_FACTORS } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it } from "vitest"
import { firstAreaId, STRIP_COPY, toScoreStrip, waitingStrip } from "../score-strip-view.ts"

describe("firstAreaId", () => {
	it("mendahulukan Coblong, lalu kecamatan pertama, lalu kosong", () => {
		expect(firstAreaId(AREA_SUMMARIES)).toBe(COBLONG_DETAIL.id)
		const others = AREA_SUMMARIES.filter((area) => area.name !== "Coblong")
		expect(firstAreaId(others)).toBe(others[0]?.id)
		expect(firstAreaId([])).toBeNull()
	})
})

describe("toScoreStrip", () => {
	it("menyebut peringkat serta faktor terkuat dan terlemah dari data", () => {
		const view = toScoreStrip({ ...COBLONG_DETAIL, factors: SIX_FACTORS }, 30)
		expect(view.name).toBe("Coblong")
		expect(view.text).toMatch(
			/^Dari 100, peringkat \d+ dari 30\. Paling kuat di .+, paling lemah di .+\.$/,
		)
		expect(view.factors).toHaveLength(6)
	})

	it("tidak menyebut faktor saat datanya kosong", () => {
		expect(toScoreStrip({ ...COBLONG_DETAIL, factors: [] }, 30).text).toMatch(/dari 30\.$/)
	})
})

describe("waitingStrip", () => {
	it("membedakan sedang memuat dan gagal", () => {
		expect(waitingStrip(false).name).toBe(STRIP_COPY.loading)
		expect(waitingStrip(true)).toMatchObject({ name: STRIP_COPY.failed, text: STRIP_COPY.retry })
	})
})
