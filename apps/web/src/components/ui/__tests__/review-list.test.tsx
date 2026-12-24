import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ReviewList } from "../review-list.tsx"

describe("ReviewList", () => {
	it("menampilkan setiap label dengan nilainya sebagai daftar definisi", () => {
		const long = "x".repeat(300)
		render(
			<ReviewList
				rows={[
					{ label: "Nama", value: "Rani" },
					{ label: "Email", value: long },
				]}
				className="kelas-tambahan"
			/>,
		)
		expect(screen.getAllByRole("term").map((node) => node.textContent)).toEqual(["Nama", "Email"])
		expect(screen.getByText(long)).toHaveClass("[overflow-wrap:anywhere]")
		expect(document.querySelector("dl")).toHaveClass("kelas-tambahan")
	})

	it("tetap rapi tanpa baris", () => {
		render(<ReviewList rows={[]} />)
		expect(screen.queryByRole("term")).toBeNull()
	})
})
