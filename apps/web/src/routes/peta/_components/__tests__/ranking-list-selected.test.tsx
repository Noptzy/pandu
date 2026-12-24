import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { RankingList } from "../ranking-list.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

const scrollIntoView = vi.fn()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	scrollIntoView.mockClear()
	Element.prototype.scrollIntoView = scrollIntoView
})

function setup(count?: number, overrides?: Parameters<typeof createPetaWrapper>[1]) {
	const { wrapper, queryClient } = createPetaWrapper(count, overrides)
	const view = render(<RankingList />, { wrapper })
	return { queryClient, user: userEvent.setup(), rerender: () => view.rerender(<RankingList />) }
}

function options() {
	return screen.queryAllByRole("option")
}

describe("RankingList kecamatan terpilih", () => {
	it("menandai hanya satu pilihan dan nol pilihan bila alamat kosong", () => {
		setup()
		expect(
			options().filter((option) => option.getAttribute("aria-selected") === "true"),
		).toHaveLength(0)
		expect(options().every((option) => option.getAttribute("aria-selected") === "false")).toBe(true)
	})

	it("menyebut dipilih hanya di nama baris terpilih", () => {
		resetRouteApi({ area: 0 })
		setup()
		expect(screen.getAllByRole("option", { name: /dipilih/ })).toHaveLength(1)
		expect(screen.getByRole("option", { name: /Kiaracondong.*, dipilih$/ })).toBeVisible()
	})

	it("memakai nomor 0 sebagai pilihan sah", () => {
		resetRouteApi({ area: 0 })
		setup()
		expect(screen.getByRole("option", { name: /Kiaracondong/ })).toHaveAttribute(
			"aria-selected",
			"true",
		)
	})

	it("memilih ulang kecamatan yang sudah terpilih saat barisnya diklik lagi", async () => {
		resetRouteApi({ area: 11 })
		const { user } = setup()
		await user.click(screen.getByRole("option", { name: /Coblong/ }))
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})
