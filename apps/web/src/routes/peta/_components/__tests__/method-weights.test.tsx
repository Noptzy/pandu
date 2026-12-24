import { render, renderHook, screen, within } from "@testing-library/react"
import type { MethodProfile } from "@web/components/features/area/method-content.ts"
import {
	type MethodView,
	type MethodWeightRow,
	useMethodDrawer,
} from "@web/routes/peta/_hooks/use-method-drawer.ts"
import { afterEach, describe, expect, it } from "vitest"
import { MethodWeights } from "../method-weights.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

function viewFor(profile: MethodProfile): MethodView {
	return renderHook(() => useMethodDrawer(profile)).result.current
}

function renderWith(view: MethodView) {
	return render(<MethodWeights view={view} />)
}

function rowWith(overrides: Partial<MethodWeightRow>): MethodWeightRow {
	return {
		key: "demand",
		name: "Permintaan",
		hint: "Petunjuk singkat",
		value: 20,
		barWidth: "80%",
		...overrides,
	}
}

function rows(): HTMLElement[] {
	return within(screen.getAllByRole("list")[0] as HTMLElement).getAllByRole("listitem")
}

describe.each(["light", "dark"])("MethodWeights in %s mode", (mode) => {
	it("shows the section title and the 100 total", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		renderWith(viewFor("kopi"))

		expect(screen.getByRole("heading", { level: 3, name: "Bobot bawaan kedai kopi" })).toBeVisible()
		expect(screen.getByText("Total 100")).toBeVisible()
	})

	it("paints the bars and swatches with tokens only", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		const { container } = renderWith(viewFor("kopi"))

		for (const swatch of container.querySelectorAll("[data-ramp]")) {
			expect(swatch.className).toMatch(/bg-score-[0-4]/)
		}
		expect(container.innerHTML).not.toMatch(/#[0-9a-f]{3,8}/i)
	})
})

describe("MethodWeights", () => {
	it("lists six criteria with a name, a number and a plain hint each", () => {
		renderWith(viewFor("kopi"))

		expect(rows()).toHaveLength(6)
		for (const row of viewFor("kopi").weights) {
			const item = screen.getByText(row.name).closest("li") as HTMLElement
			expect(within(item).getByText(String(row.value))).toBeInTheDocument()
			expect(within(item).getByText(row.hint)).toBeInTheDocument()
		}
	})

	it("sizes each bar from its weight", () => {
		const { container } = renderWith(viewFor("kopi"))

		const widths = [...container.querySelectorAll<HTMLElement>("li .bg-accent")].map(
			(bar) => bar.style.width,
		)
		expect(widths).toEqual(["80%", "80%", "80%", "60%", "60%", "40%"])
	})

	it("hides the bars from assistive tech because the number sits beside them", () => {
		const { container } = renderWith(viewFor("kopi"))

		for (const track of container.querySelectorAll("li .bg-surface-3")) {
			expect(track).toHaveAttribute("aria-hidden", "true")
		}
	})

	it("states the eatery profile in the title", () => {
		renderWith(viewFor("makan"))

		expect(
			screen.getByRole("heading", { level: 3, name: "Bobot bawaan warung makan" }),
		).toBeVisible()
	})

	it("explains the four verdicts and their color swatches", () => {
		const { container } = renderWith(viewFor("kopi"))

		for (const text of [
			"80 ke atas: sangat potensial",
			"65 ke atas: potensial",
			"50 ke atas: perlu cek lapangan",
			"di bawah 50: kurang potensial",
		]) {
			expect(screen.getByText(text)).toBeVisible()
		}
		const ramps = [...container.querySelectorAll("[data-ramp]")].map((swatch) =>
			swatch.getAttribute("data-ramp"),
		)
		expect(ramps).toEqual(["4", "3", "2", "1"])
	})

	it("explains how map colors follow the ranking", () => {
		renderWith(viewFor("kopi"))

		expect(screen.getByText(viewFor("kopi").rankingNote)).toBeVisible()
	})

	it("collapses the verdict grid to one column on a phone", () => {
		renderWith(viewFor("kopi"))

		const verdicts = screen.getAllByRole("list")[1]
		expect(verdicts).toHaveClass("grid-cols-2", "max-[900px]:grid-cols-1")
	})

	it("renders no rows and no crash when there are no weights", () => {
		renderWith({ ...viewFor("kopi"), weights: [] })

		expect(screen.getByRole("heading", { level: 3 })).toBeVisible()
		expect(screen.queryByText("Permintaan")).not.toBeInTheDocument()
	})

	it("renders a single weight", () => {
		renderWith({ ...viewFor("kopi"), weights: [rowWith({})] })

		expect(rows()).toHaveLength(1)
		expect(screen.getByText("Permintaan")).toBeVisible()
	})

	it("keeps very long unbroken names and hints in shrinkable cells", () => {
		const name = "Nama".repeat(80)
		renderWith({ ...viewFor("kopi"), weights: [rowWith({ name, hint: "Hint".repeat(80) })] })

		expect(screen.getByText(name)).toHaveClass("min-w-0")
		expect(screen.getByText(name).closest("li")).toHaveClass("grid-cols-[minmax(0,1fr)_auto]")
	})

	it("shows a zero and a full-scale weight as empty and full bars", () => {
		const { container } = renderWith({
			...viewFor("kopi"),
			weights: [
				rowWith({ value: 0, barWidth: "0%" }),
				rowWith({ key: "fit", name: "Penuh", value: 25, barWidth: "100%" }),
			],
		})

		const widths = [...container.querySelectorAll<HTMLElement>("li .bg-accent")].map(
			(bar) => bar.style.width,
		)
		expect(widths).toEqual(["0%", "100%"])
	})

	it("writes hostile text as plain text", () => {
		renderWith({ ...viewFor("kopi"), weights: [rowWith({ name: "<img src=x> 100% _a_ ☕" })] })

		expect(screen.getByText("<img src=x> 100% _a_ ☕")).toBeVisible()
		expect(document.querySelector("img")).not.toBeInTheDocument()
	})
})
