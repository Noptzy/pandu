import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { PermissionBox, PermissionResult } from "../permission-box.tsx"

describe("PermissionBox", () => {
	it("menjadi wilayah bernama dengan pertanyaan dan pilihan", () => {
		render(
			<PermissionBox label="Menunggu izinmu" title="Simpan Coblong?" text="Skor 54.">
				<button type="button">Simpan</button>
			</PermissionBox>,
		)
		expect(screen.getByRole("region", { name: "Menunggu izinmu" })).toHaveTextContent("Skor 54.")
		expect(screen.getByRole("heading", { level: 4, name: "Simpan Coblong?" })).toBeVisible()
	})
})

describe("PermissionResult", () => {
	it.each([
		[true, "check"],
		[false, "x"],
	])("disimpan %s memakai ikon %s", (isDone, icon) => {
		const { container } = render(<PermissionResult isDone={isDone} lead="Coblong" rest=" beres" />)
		expect(screen.getByRole("status")).toHaveTextContent("Coblong beres")
		expect(container.querySelector(`svg[data-icon='${icon}']`)).not.toBeNull()
	})
})
