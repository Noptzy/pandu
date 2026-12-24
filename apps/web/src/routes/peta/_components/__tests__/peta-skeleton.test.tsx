import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { PetaSkeleton } from "../peta-skeleton.tsx"

describe("PetaSkeleton", () => {
	it("memberi tahu pembaca layar bahwa peta sedang dimuat", () => {
		render(<PetaSkeleton />)
		const status = screen.getByRole("status", { name: "Memuat peta dan daftar kecamatan" })
		expect(status).toHaveAttribute("aria-busy", "true")
	})

	it("menggambar rangka daftar dan peta, bukan layar kosong", () => {
		const { container } = render(<PetaSkeleton />)
		expect(container.querySelectorAll("li")).toHaveLength(9)
		expect(container.querySelector("header")).not.toBeNull()
		expect(container.querySelector("aside")).not.toBeNull()
	})

	it("menyembunyikan blok dekoratif dari pembaca layar dan tidak memuat tombol", () => {
		const { container } = render(<PetaSkeleton />)
		for (const bone of container.querySelectorAll("span.bg-surface-3")) {
			expect(bone).toHaveAttribute("aria-hidden", "true")
		}
		expect(screen.queryByRole("button")).toBeNull()
	})

	it("tidak memakai animasi berulang", () => {
		const { container } = render(<PetaSkeleton />)
		expect(container.innerHTML).not.toContain("animate-pulse")
	})
})
