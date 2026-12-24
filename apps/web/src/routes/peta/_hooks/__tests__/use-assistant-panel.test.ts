import { renderHook } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useAssistantPanel } from "../use-assistant-panel.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

function mount() {
	const { wrapper } = createPetaWrapper()
	return renderHook(() => useAssistantPanel(), { wrapper }).result.current
}

describe("useAssistantPanel", () => {
	it("memakai profil peta dan menyebut kecamatan peringkat satu", () => {
		resetRouteApi({ mode: "makan" })
		const view = mount()
		expect(view.profile).toBe("makan")
		expect(view.suggestions[2]).toBe("Kenapa Kiaracondong skornya paling tinggi?")
	})

	it("menghapus pertanyaan dari alamat tanpa menambah riwayat", () => {
		resetRouteApi({ tanya: "Cari area", area: 2 })
		const view = mount()
		expect(view.forwarded).toBe("Cari area")
		view.clearForwarded()
		const call = routeApiState.navigate.mock.calls[0]?.[0]
		expect(call.replace).toBe(true)
		expect(call.search({ tanya: "Cari area", area: 2 })).toEqual({ tanya: undefined, area: 2 })
	})
})
