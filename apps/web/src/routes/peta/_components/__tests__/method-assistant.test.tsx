import { render, renderHook, screen } from "@testing-library/react"
import type { MethodProfile } from "@web/components/features/area/method-content.ts"
import { type MethodView, useMethodDrawer } from "@web/routes/peta/_hooks/use-method-drawer.ts"
import { afterEach, describe, expect, it, vi } from "vitest"
import { MethodAssistant } from "../method-assistant.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

function viewFor(profile: MethodProfile): MethodView {
	return renderHook(() => useMethodDrawer(profile)).result.current
}

function renderWith(next: MethodView) {
	return render(<MethodAssistant view={next} />)
}

describe.each(["light", "dark"])("MethodAssistant in %s mode", (mode) => {
	it("shows the title and the three promises", () => {
		document.documentElement.classList.toggle("dark", mode === "dark")
		renderWith(viewFor("kopi"))

		expect(
			screen.getByRole("heading", { level: 3, name: "Asisten bekerja, kamu yang memutuskan" }),
		).toBeVisible()
		expect(screen.getAllByRole("listitem")).toHaveLength(3)
	})
})

describe("MethodAssistant", () => {
	it("says approvals stay with the owner and numbers come from the formula", () => {
		renderWith(viewFor("kopi"))

		expect(screen.getByText(/Angka skor selalu dari rumus/)).toBeVisible()
		expect(screen.getByText(/selalu menunggu persetujuanmu/)).toBeVisible()
	})

	it("marks the bullets with the accent color through the token", () => {
		renderWith(viewFor("kopi"))

		expect(screen.getByRole("list")).toHaveClass("list-disc", "marker:text-accent")
	})

	it("renders no bullets and no crash when there are no points", () => {
		renderWith({ ...viewFor("kopi"), assistantPoints: [] })

		expect(screen.getByRole("heading", { level: 3 })).toBeVisible()
		expect(screen.queryAllByRole("listitem")).toHaveLength(0)
	})

	it("renders a single point", () => {
		renderWith({ ...viewFor("kopi"), assistantPoints: [{ id: "satu", text: "Satu saja" }] })

		expect(screen.getAllByRole("listitem")).toHaveLength(1)
	})

	it("renders fifty points in order", () => {
		const points = Array.from({ length: 50 }, (_, index) => ({
			id: `poin-${index}`,
			text: `Poin ke ${index}`,
		}))
		renderWith({ ...viewFor("kopi"), assistantPoints: points })

		const items = screen.getAllByRole("listitem")
		expect(items).toHaveLength(50)
		expect(items[49]).toHaveTextContent("Poin ke 49")
	})

	it("keeps two points with identical text apart by their ids", () => {
		const errors = vi.spyOn(console, "error").mockImplementation(() => undefined)
		renderWith({
			...viewFor("kopi"),
			assistantPoints: [
				{ id: "a", text: "Sama persis" },
				{ id: "b", text: "Sama persis" },
			],
		})

		expect(screen.getAllByText("Sama persis")).toHaveLength(2)
		expect(errors).not.toHaveBeenCalled()
		errors.mockRestore()
	})

	it("keeps a long unbroken point and title inside a shrinkable section", () => {
		const point = "poin-tanpa-spasi-".repeat(40)
		renderWith({
			...viewFor("kopi"),
			assistantTitle: "Judul".repeat(60),
			assistantPoints: [{ id: "panjang", text: point }],
		})

		expect(screen.getByText(point)).toBeVisible()
		expect(screen.getByRole("heading", { level: 3 }).parentElement).toHaveClass("min-w-0")
	})

	it("writes hostile text as plain text", () => {
		renderWith({
			...viewFor("kopi"),
			assistantPoints: [{ id: "aneh", text: "<script>x</script> 100% _a_ 🙂" }],
		})

		expect(screen.getByText("<script>x</script> 100% _a_ 🙂")).toBeVisible()
		expect(document.querySelector("script")).not.toBeInTheDocument()
	})
})
