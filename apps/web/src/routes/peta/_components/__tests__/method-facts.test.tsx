import { render, renderHook, screen } from "@testing-library/react"
import type { MethodProfile } from "@web/components/features/area/method-content.ts"
import { type MethodView, useMethodDrawer } from "@web/routes/peta/_hooks/use-method-drawer.ts"
import { afterEach, describe, expect, it } from "vitest"
import { MethodFacts } from "../method-facts.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

function viewFor(profile: MethodProfile): MethodView {
	return renderHook(() => useMethodDrawer(profile)).result.current
}

function renderWith(next: MethodView) {
	return render(<MethodFacts view={next} />)
}

function terms(container: HTMLElement): string[] {
	return [...container.querySelectorAll("dt")].map((term) => term.textContent ?? "")
}

describe.each(["light", "dark"])("MethodFacts in %s mode", (mode) => {
	it("shows the title and the four facts", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		const { container } = renderWith(viewFor("kopi"))

		expect(screen.getByRole("heading", { level: 3, name: "Data dan privasi" })).toBeVisible()
		expect(terms(container)).toEqual(["Sumber", "Batasan", "Privasi", "Biaya"])
	})
})

describe("MethodFacts", () => {
	it("credits every data source", () => {
		renderWith(viewFor("kopi"))

		for (const source of ["OpenStreetMap", "Overture Maps", "BPS", "Open Data Kota Bandung"]) {
			expect(screen.getByText(new RegExp(source))).toBeVisible()
		}
	})

	it("says no personal data is collected without an account and saving needs one", () => {
		renderWith(viewFor("kopi"))

		expect(screen.getByText(/Tanpa akun, PANDU tidak mengumpulkan data pribadimu/)).toBeVisible()
		expect(screen.getByText(/Menyimpan incaran memerlukan akun/)).toBeVisible()
	})

	it("names everything an account stores, including the name", () => {
		renderWith(viewFor("kopi"))

		expect(
			screen.getByText(/yang disimpan hanya nama, email, profil usaha, dan area incaranmu/),
		).toBeVisible()
	})

	it("pairs each term with exactly one description", () => {
		const { container } = renderWith(viewFor("kopi"))

		expect(container.querySelectorAll("dt")).toHaveLength(4)
		expect(container.querySelectorAll("dd")).toHaveLength(4)
	})

	it("stacks term over description on a phone", () => {
		const { container } = renderWith(viewFor("kopi"))

		for (const row of container.querySelectorAll("dl > div")) {
			expect(row).toHaveClass("grid-cols-[88px_minmax(0,1fr)]", "max-[900px]:grid-cols-1")
		}
	})

	it("renders no facts and no crash when the list is empty", () => {
		const { container } = renderWith({ ...viewFor("kopi"), facts: [] })

		expect(screen.getByRole("heading", { level: 3 })).toBeVisible()
		expect(container.querySelectorAll("dt")).toHaveLength(0)
	})

	it("renders a single fact", () => {
		const { container } = renderWith({
			...viewFor("kopi"),
			facts: viewFor("kopi").facts.slice(0, 1),
		})

		expect(terms(container)).toEqual(["Sumber"])
	})

	it("renders sixty facts in order", () => {
		const facts = Array.from({ length: 60 }, (_, index) => ({
			id: `fakta-${index}`,
			label: `Fakta ${index}`,
			text: `Isi ${index}`,
		}))
		const { container } = renderWith({ ...viewFor("kopi"), facts })

		expect(terms(container)).toHaveLength(60)
		expect(terms(container)[59]).toBe("Fakta 59")
	})

	it("lets a long unbroken description shrink instead of widening the sheet", () => {
		const text = "https://contoh.id/".repeat(50)
		renderWith({
			...viewFor("kopi"),
			facts: [{ id: "panjang", label: "Label".repeat(20), text }],
		})

		expect(screen.getByText(text)).toHaveClass("min-w-0")
	})

	it("writes hostile text as plain text", () => {
		renderWith({
			...viewFor("kopi"),
			facts: [{ id: "aneh", label: "Aneh", text: "<b>tebal</b> 100% _a_ ☕" }],
		})

		expect(screen.getByText("<b>tebal</b> 100% _a_ ☕")).toBeVisible()
		expect(document.querySelector("b")).not.toBeInTheDocument()
	})
})
