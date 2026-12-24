import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Page, PageHead } from "../page.tsx"

describe("PageHead", () => {
	it("menampilkan judul, keterangan, dan tindakan", () => {
		render(
			<Page className="grid">
				<PageHead
					title="Produksi"
					subtitle="Besok"
					actions={<button type="button">Pakai</button>}
				/>
			</Page>,
		)
		expect(screen.getByRole("heading", { level: 2, name: "Produksi" })).toBeVisible()
		expect(screen.getByText("Besok")).toBeVisible()
		expect(screen.getByRole("button", { name: "Pakai" })).toBeVisible()
	})

	it("tidak menyisakan ruang kosong tanpa keterangan dan tindakan", () => {
		const { container } = render(<PageHead title="Pengaturan" />)
		expect(container.querySelector("p")).toBeNull()
		expect(container.firstElementChild?.childElementCount).toBe(1)
	})
})
