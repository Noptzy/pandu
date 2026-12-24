import { describe, expect, it } from "vitest"
import { approvalBadge } from "../approval-count.ts"

describe("approvalBadge", () => {
	it("hides the badge when nothing waits", () => {
		expect(approvalBadge(0)).toBeNull()
	})

	it("shows the number as text", () => {
		expect(approvalBadge(1)).toBe("1")
		expect(approvalBadge(42)).toBe("42")
		expect(approvalBadge(99)).toBe("99")
	})

	it("caps big numbers so the pill stays small", () => {
		expect(approvalBadge(100)).toBe("99+")
		expect(approvalBadge(1_000_000)).toBe("99+")
	})

	it("hides the badge for values that are not a real count", () => {
		expect(approvalBadge(-3)).toBeNull()
		expect(approvalBadge(Number.NaN)).toBeNull()
		expect(approvalBadge(Number.POSITIVE_INFINITY)).toBeNull()
		expect(approvalBadge(0.9)).toBeNull()
	})

	it("drops the fraction of a number that is not whole", () => {
		expect(approvalBadge(2.8)).toBe("2")
	})
})
