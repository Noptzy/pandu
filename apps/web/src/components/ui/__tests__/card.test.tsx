import { render, screen, within } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Card, CardBody, CardHeader } from "../card.tsx"

describe("Card", () => {
	it("renders children inside a bordered rounded surface", () => {
		render(<Card data-testid="card">Isi kartu</Card>)
		const card = screen.getByTestId("card")
		expect(card).toHaveTextContent("Isi kartu")
		expect(card).toHaveClass("rounded-lg", "border", "border-border", "bg-surface")
	})

	it("renders an empty card without crashing", () => {
		render(<Card data-testid="card" />)
		expect(screen.getByTestId("card")).toBeEmptyDOMElement()
	})

	it("passes html attributes and merges a caller class", () => {
		render(
			<Card role="region" aria-label="Ringkasan" className="mt-4">
				Isi
			</Card>,
		)
		const card = screen.getByRole("region", { name: "Ringkasan" })
		expect(card).toHaveClass("mt-4", "rounded-lg")
	})
})

describe("CardHeader", () => {
	it("renders the title as a level three heading without a divider", () => {
		const { container } = render(<CardHeader title="Ringkasan" />)
		expect(screen.getByRole("heading", { level: 3, name: "Ringkasan" })).toHaveClass(
			"text-[16px]",
			"leading-[22px]",
		)
		expect(container.firstElementChild).toHaveClass("flex", "justify-between", "gap-4", "px-5")
		expect(container.firstElementChild).not.toHaveClass("border-b")
	})

	it("renders the description in faint small text when given", () => {
		render(<CardHeader title="Ringkasan" description="Data 30 hari terakhir" />)
		expect(screen.getByText("Data 30 hari terakhir")).toHaveClass(
			"mt-0.5",
			"text-[13px]",
			"text-text-faint",
		)
	})

	it("leaves out the description and actions when not given", () => {
		const { container } = render(<CardHeader title="Ringkasan" />)
		expect(container.querySelector("p")).toBeNull()
		expect(container.firstElementChild?.children).toHaveLength(1)
	})

	it("renders actions on the right side", () => {
		const { container } = render(
			<CardHeader title="Ringkasan" actions={<button type="button">Unduh</button>} />,
		)
		const row = container.firstElementChild as HTMLElement
		expect(row.children).toHaveLength(2)
		expect(within(row).getByRole("button", { name: "Unduh" })).toBeInTheDocument()
		expect(row.lastElementChild).toBe(screen.getByRole("button", { name: "Unduh" }))
	})
})

describe("CardBody", () => {
	it("pads its content to line up with the header", () => {
		render(<CardBody data-testid="body">Isi</CardBody>)
		expect(screen.getByTestId("body")).toHaveClass("px-5", "pt-1", "pb-5")
	})

	it("lets a caller class replace the padding", () => {
		render(
			<CardBody data-testid="body" className="p-0">
				Isi
			</CardBody>,
		)
		const body = screen.getByTestId("body")
		expect(body).toHaveClass("p-0")
		expect(body).not.toHaveClass("px-5", "pt-1", "pb-5")
	})
})
