import { QueryClientProvider } from "@tanstack/react-query"
import { renderHook } from "@testing-library/react"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { type ReactNode, Suspense } from "react"
import { describe, expect, it, vi } from "vitest"
import { type AnswerMapInput, useAnswerMap } from "../use-answer-map.ts"

function mount(input: Partial<AnswerMapInput>) {
	const { queryClient } = createPetaWrapper()
	const wrapper = (props: { children: ReactNode }) => (
		<QueryClientProvider client={queryClient}>
			<Suspense>{props.children}</Suspense>
		</QueryClientProvider>
	)
	const all: AnswerMapInput = {
		mode: "kopi",
		areaIds: [],
		pickedArea: null,
		onPick: vi.fn(),
		...input,
	}
	return renderHook(() => useAnswerMap(all), { wrapper }).result.current
}

describe("useAnswerMap", () => {
	it("menampilkan seluruh kota berperingkat bila jawaban tidak menyebut kecamatan", () => {
		expect(mount({})).toMatchObject({ ranks: true, letterIds: [], selectedId: null })
	})

	it("memberi huruf sesuai urutan peringkat pada perbandingan", () => {
		const map = mount({ areaIds: [9, 4, 2] })
		expect(map.ranks).toBe(false)
		expect(map.embeddedOn).toEqual([9, 4, 2])
		expect([...(map.letterIds ?? [])].sort()).toEqual([2, 4, 9])
	})

	it("menyorot satu kecamatan, tetapi pilihan pengguna menang", () => {
		expect(mount({ areaIds: [4] })).toMatchObject({ selectedId: 4, letterIds: [] })
		expect(mount({ areaIds: [4], pickedArea: 8 }).selectedId).toBe(8)
	})

	it("hanya menyalakan titik usaha yang relevan", () => {
		expect(mount({ mode: "makan" }).layers).toEqual({ kafe: false, resto: true, kudapan: false })
	})
})
