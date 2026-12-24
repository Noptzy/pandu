import { act, renderHook, waitFor } from "@testing-library/react"
import { useTheme } from "@web/libs/theme"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { afterEach, describe, expect, it } from "vitest"
import type { AnswerMode } from "../answer-profile.ts"
import { useMapCaption } from "../use-map-caption.ts"

const mount = (mode: AnswerMode, picked: number | null) =>
	renderHook(() => useMapCaption(mode, picked), { wrapper: createPetaWrapper().wrapper }).result

const toggleTheme = () => {
	const theme = renderHook(() => useTheme())
	act(() => theme.result.current.toggle())
	theme.unmount()
}

afterEach(() => {
	document.documentElement.classList.remove("dark")
	localStorage.clear()
})

describe("useMapCaption", () => {
	it("menjelaskan arti warna sebelum ada yang dipilih", () => {
		expect(mount("kopi", null).current).toEqual({
			name: null,
			text: "Makin tua warnanya, makin tinggi skornya. Titik kecil itu kafe.",
		})
		expect(mount("makan", null).current.text).toContain("restoran")
		expect(mount("sebaran", null).current.text).toContain("makin padat")
	})

	it("menyebut warna terang di mode gelap karena skor tinggi berwarna terang", () => {
		const result = mount("kopi", null)
		toggleTheme()
		expect(result.current.text).toBe(
			"Makin terang warnanya, makin tinggi skornya. Titik kecil itu kafe.",
		)
		expect(mount("sebaran", null).current.text).toMatch(/^Makin terang warnanya, makin padat/)
	})

	it("menyebut skor kecamatan yang dipilih", async () => {
		const result = mount("kopi", 1)
		await waitFor(() => expect(result.current.name).not.toBeNull())
		expect(result.current.text).toMatch(/^, skor \d+, peringkat \d+ dari 30$/)
		expect(mount("sebaran", 1).current.text).toMatch(/^, \d+ tempat makan$/)
	})

	it("kembali ke penjelasan bila kecamatan tidak dikenal", () => {
		expect(mount("kopi", 999).current.name).toBeNull()
	})
})
