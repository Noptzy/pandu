import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import type { FactorView } from "../card-factors.ts"
import { FactorRow } from "../factor-row.tsx"

const FACTOR: FactorView = {
	key: "demand",
	label: "Permintaan",
	value: "83",
	scale: "scaleX(0.83)",
	isLead: true,
	detail: "Bobot 20, menyumbang 16,6 poin",
}

function setup(factor: Partial<FactorView> = {}) {
	return render(
		<ul>
			<FactorRow factor={{ ...FACTOR, ...factor }} />
		</ul>,
	)
}

describe("FactorRow", () => {
	it("menampilkan nama, nilai, bobot, dan bar unggul", () => {
		const { container } = setup()
		expect(screen.getByText("Permintaan")).toBeVisible()
		expect(screen.getByText("83")).toBeVisible()
		expect(screen.getByText("Bobot 20, menyumbang 16,6 poin")).toBeVisible()
		expect(container.querySelector("[data-lead='true']")).not.toBeNull()
	})

	it("tidak menandai unggul bila nilainya rendah", () => {
		const { container } = setup({ isLead: false, value: "10", scale: "scaleX(0.10)" })
		expect(container.querySelector("[data-lead='true']")).toBeNull()
	})

	it("membungkus nama faktor yang sangat panjang", () => {
		setup({ label: "P".repeat(200) })
		expect(screen.getByText("P".repeat(200))).toHaveClass("[overflow-wrap:anywhere]")
	})
})
