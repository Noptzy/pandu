import { render } from "@testing-library/react"
import { AREA_SUMMARIES } from "@web/test-utils/api-fixtures.ts"
import { describe, expect, it } from "vitest"
import { toAreaShapes } from "../shape-model.ts"
import { ShapeOverlay } from "../shape-overlay.tsx"
import { toShapesView } from "../shape-view.ts"
import { TWO_AREAS } from "./shape-fixtures.ts"

const VIEW = toShapesView(toAreaShapes(TWO_AREAS), AREA_SUMMARIES, "kopi", 3)

function show(focusId: number | null) {
	const { container } = render(
		<svg aria-hidden="true">
			<ShapeOverlay view={VIEW} focusId={focusId} />
		</svg>,
	)
	return container
}

describe("ShapeOverlay", () => {
	it("menggambar garis pilihan dan nomor peringkat", () => {
		const container = show(15)
		expect(container.querySelector("[data-focus-area='15']")).not.toBeNull()
		expect(container.querySelectorAll("text")).toHaveLength(VIEW.marks.length)
	})

	it("tanpa garis bila pilihannya tidak ada di peta", () => {
		expect(show(null).querySelector("[data-focus-area]")).toBeNull()
		expect(show(999).querySelector("[data-focus-area]")).toBeNull()
	})
})
