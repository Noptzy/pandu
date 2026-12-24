import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AreaPicker } from "../area-picker.tsx"

setupApiServer()
beforeEach(() => mockPetaApi())

async function mount(value: number | null) {
	const onPick = vi.fn()
	renderInRouter(
		<AreaPicker label="Pilih kecamatan" mode="kopi" ranks={3} value={value} onPick={onPick} />,
		createTestQueryClient(),
	)
	const radios = await screen.findAllByRole("radio")
	return { radios, onPick, user: userEvent.setup() }
}

describe("AreaPicker", () => {
	it("berupa kelompok pilihan dengan satu wilayah terpilih", async () => {
		await mount(15)
		expect(screen.getByRole("radiogroup", { name: "Pilih kecamatan" })).toBeInTheDocument()
		expect(screen.getAllByRole("radio", { checked: true })).toHaveLength(1)
	})

	it("memilih wilayah yang diklik", async () => {
		const { radios, onPick, user } = await mount(null)
		const [first] = radios
		await user.click(first as HTMLElement)
		expect(onPick).toHaveBeenCalledWith(Number(first?.getAttribute("data-area")))
	})

	it("hanya punya satu perhentian Tab dan pindah dengan panah", async () => {
		const { radios, onPick, user } = await mount(null)
		expect(radios.filter((radio) => radio.tabIndex === 0)).toHaveLength(1)
		await user.tab()
		expect(radios[0]).toHaveFocus()
		await user.keyboard("{ArrowRight}")
		expect(onPick).toHaveBeenCalledWith(Number(radios[1]?.getAttribute("data-area")))
		expect(radios[1]).toHaveFocus()
	})
})
