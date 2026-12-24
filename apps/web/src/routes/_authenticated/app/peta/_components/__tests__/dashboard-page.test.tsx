import { render, screen } from "@testing-library/react"
import { describe, expect, it, vi } from "vitest"
import { DashboardPage } from "../dashboard-page.tsx"

vi.mock("../dashboard-map.tsx", () => ({ DashboardMap: () => <p>peta</p> }))
vi.mock("../map-tools.tsx", () => ({ MapTools: () => <p>alat</p> }))
vi.mock("../side-panel.tsx", () => ({ SidePanel: () => <p>panel</p> }))
vi.mock("../remove-dialog.tsx", () => ({ RemoveDialog: () => <p>dialog</p> }))

describe("DashboardPage", () => {
	it("menyusun peta, alat, panel, dan dialog", () => {
		render(<DashboardPage />)
		expect(screen.getByRole("region", { name: "Peta F&B Kota Bandung" })).toHaveTextContent(
			"petaalatpanel",
		)
		expect(screen.getByText("dialog")).toBeInTheDocument()
	})
})
