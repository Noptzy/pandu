import { render, screen } from "@testing-library/react"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { MapLegend } from "../map-legend.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
})

describe("MapLegend", () => {
	it("menjelaskan skor kedai kopi dengan lima warna dari bawah ke atas", () => {
		const { container } = render(<MapLegend />)
		expect(screen.getByRole("region", { name: "Keterangan warna peta" })).toBeVisible()
		expect(screen.getByText("Skor kedai kopi")).toBeVisible()
		expect(screen.getByText("Peringkat bawah")).toBeVisible()
		expect(screen.getByText("Peringkat atas")).toBeVisible()
		const swatches = container.querySelectorAll("[aria-hidden='true'] > span")
		expect([...swatches].map((swatch) => swatch.className.match(/bg-score-\d/)?.[0])).toEqual([
			"bg-score-0",
			"bg-score-1",
			"bg-score-2",
			"bg-score-3",
			"bg-score-4",
		])
	})

	it("mengikuti mode warung makan", () => {
		resetRouteApi({ mode: "makan" })
		render(<MapLegend />)
		expect(screen.getByText("Skor warung makan")).toBeVisible()
	})

	it("memakai label kepadatan pada mode kepadatan", () => {
		resetRouteApi({ mode: "sebaran" })
		render(<MapLegend />)
		expect(screen.getByText("Kepadatan usaha F&B")).toBeVisible()
		expect(screen.getByText("Paling jarang")).toBeVisible()
		expect(screen.getByText("Paling padat")).toBeVisible()
		expect(screen.queryByText("Peringkat bawah")).toBeNull()
	})

	it("pindah ke kanan atas di HP agar tidak menutup kontrol zoom", () => {
		render(<MapLegend />)
		const legend = screen.getByRole("region", { name: "Keterangan warna peta" })
		expect(legend).toHaveClass(
			"max-[900px]:top-[112px]",
			"max-[900px]:right-3",
			"max-[900px]:w-[196px]",
		)
	})

	it("hanya memakai token warna agar tampil di mode terang dan gelap", () => {
		document.documentElement.classList.add("dark")
		try {
			const { container } = render(<MapLegend />)
			expect(container.innerHTML).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i)
		} finally {
			document.documentElement.classList.remove("dark")
		}
	})
})
