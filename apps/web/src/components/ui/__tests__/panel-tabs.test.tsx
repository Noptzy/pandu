import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useState } from "react"
import { describe, expect, it } from "vitest"
import { PanelTabs } from "../panel-tabs.tsx"

function Probe() {
	const [value, setValue] = useState("satu")
	return (
		<PanelTabs
			label="Isi"
			value={value}
			onChange={setValue}
			tabs={[
				{ id: "satu", label: "Satu", content: <p>isi satu</p> },
				{ id: "dua", label: "Dua", content: <p>isi dua</p> },
			]}
			trailing={<button type="button">luaskan</button>}
		/>
	)
}

describe("PanelTabs", () => {
	it("menampilkan panel tab terpilih dan berpindah lewat panah", async () => {
		render(<Probe />)
		const user = userEvent.setup()
		expect(screen.getByRole("tablist", { name: "Isi" })).toBeVisible()
		expect(screen.getByRole("tabpanel")).toHaveTextContent("isi satu")
		await user.tab()
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("tab", { name: "Dua" })).toHaveAttribute("aria-selected", "true")
		expect(screen.getByRole("tabpanel")).toHaveTextContent("isi dua")
		expect(screen.getByRole("button", { name: "luaskan" })).toBeVisible()
	})
})
