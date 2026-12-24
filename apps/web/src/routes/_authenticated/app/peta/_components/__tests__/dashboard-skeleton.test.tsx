import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { DashboardSkeleton } from "../dashboard-skeleton.tsx"

describe("DashboardSkeleton", () => {
	it("mengumumkan bahwa peta sedang dimuat", () => {
		render(<DashboardSkeleton />)
		expect(screen.getByRole("status", { name: "Memuat peta" })).toHaveAttribute("aria-busy", "true")
	})
})
