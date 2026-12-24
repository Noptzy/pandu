import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ApprovalDetails } from "../approval-details.tsx"

describe("ApprovalDetails", () => {
	it("menampilkan pasangan label dan nilai, juga bila labelnya sama", () => {
		render(
			<ApprovalDetails
				details={[
					{ label: "17 Desember", value: "Seblak, 4" },
					{ label: "17 Desember", value: "Dimsum, 2" },
				]}
			/>,
		)
		expect(screen.getAllByRole("term")).toHaveLength(2)
		expect(screen.getAllByRole("definition").map((item) => item.textContent)).toEqual([
			"Seblak, 4",
			"Dimsum, 2",
		])
	})
})
