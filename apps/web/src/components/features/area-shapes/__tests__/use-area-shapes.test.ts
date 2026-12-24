import { renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { describe, expect, it } from "vitest"
import { useAreaShapes } from "../use-area-shapes.ts"

setupApiServer()

describe("useAreaShapes", () => {
	it("menggabungkan bentuk dan skor semua kecamatan", async () => {
		const { result } = renderHook(() => useAreaShapes("makan", 3), {
			wrapper: createPetaWrapper().wrapper,
		})
		await waitFor(() => expect(result.current.shapes).toHaveLength(30))
		expect(result.current.marks).toHaveLength(3)
	})

	it("kosong tetapi aman sebelum data datang", () => {
		const { result } = renderHook(() => useAreaShapes("kopi", 3), {
			wrapper: queryWrapper(createTestQueryClient()),
		})
		expect(result.current).toMatchObject({ shapes: [], marks: [] })
	})
})
