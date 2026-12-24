import { render, screen, within } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { SettingsSection } from "../settings-section.tsx"

describe("SettingsSection", () => {
	it("menjadi wilayah bernama dengan judul, keterangan, dan isi", () => {
		render(
			<SettingsSection title="Nama usaha" description="Tampil di menu.">
				isi
			</SettingsSection>,
		)
		const section = within(screen.getByRole("region", { name: "Nama usaha" }))
		expect(section.getByRole("heading", { level: 3, name: "Nama usaha" })).toBeVisible()
		expect(section.getByText("Tampil di menu.")).toBeVisible()
		expect(section.getByText("isi")).toBeVisible()
	})
})
