import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Bone } from "../bone.tsx"

describe("Bone", () => {
	it("menjadi blok kosong yang disembunyikan dari pembaca layar dan memakai token", () => {
		const { container } = render(<Bone className="h-4 w-8" />)
		const bone = container.firstElementChild
		expect(bone).toHaveAttribute("aria-hidden", "true")
		expect(bone).toHaveClass("bg-surface-3", "h-4", "w-8")
	})
})
