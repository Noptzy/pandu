import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { AuthHeading } from "../auth-heading.tsx"

describe("AuthHeading", () => {
	it("menampilkan judul sebagai h1 dan kalimat di bawahnya", () => {
		render(<AuthHeading title="Masuk ke PANDU" subtitle="Lanjutkan analisis" />)
		expect(screen.getByRole("heading", { level: 1, name: "Masuk ke PANDU" })).toBeInTheDocument()
		expect(screen.getByText("Lanjutkan analisis")).toHaveClass("mt-2", "text-text-muted")
	})

	it("tidak membuat paragraf kosong tanpa kalimat bawah", () => {
		const { container } = render(<AuthHeading title="Judul" />)
		expect(container.querySelector("p")).toBeNull()
	})

	it("mengumumkan kalimat bawah bila diminta", () => {
		render(<AuthHeading title="Judul" subtitle="Masuk sebagai a@b.id" subtitleRole="status" />)
		expect(screen.getByRole("status")).toHaveTextContent("Masuk sebagai a@b.id")
	})

	it("menahan judul sangat panjang tanpa merusak struktur", () => {
		const title = "Judul ".repeat(100).trim()
		render(<AuthHeading title={title} />)
		expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent(title)
	})
})
