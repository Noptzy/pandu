import { renderHook, waitFor } from "@testing-library/react"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { describe, expect, it } from "vitest"
import { useScoreArt } from "../use-score-art.ts"

describe("useScoreArt", () => {
	it("mengambil tiga kecamatan teratas", async () => {
		const { result } = renderHook(useScoreArt, { wrapper: createPetaWrapper().wrapper })
		await waitFor(() => expect(result.current.top).toHaveLength(3))
		expect(result.current.top.map((area) => area.rank)).toEqual([1, 2, 3])
	})
})
