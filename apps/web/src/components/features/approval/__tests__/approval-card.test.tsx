import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { Approval } from "@web/libs/api"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse } from "msw"
import { describe, expect, it, vi } from "vitest"
import { ApprovalCard } from "../approval-card.tsx"

setupApiServer()

const APPROVAL: Approval = {
	id: "a",
	kind: "save_watchlist",
	status: "pending",
	title: "Simpan Coblong?",
	description: "Ke daftar incaran",
	details: [{ label: "Area", value: "Coblong" }],
	requestedAt: "2026-12-24T00:00:00Z",
}

function setup(approval: Approval = APPROVAL) {
	const onDecided = vi.fn()
	render(<ApprovalCard approval={approval} onDecided={onDecided} />, {
		wrapper: queryWrapper(createTestQueryClient()),
	})
	return { onDecided, user: userEvent.setup() }
}

const labels = () => screen.getAllByRole("button").map((button) => button.textContent)

describe("ApprovalCard", () => {
	it.each([
		["save_watchlist", ["Jangan simpan", "Simpan"]],
		["save_production_plan", ["Jangan dulu", "Pakai rencana"]],
		["delete_duplicate_sales", ["Biarkan", "Hapus baris ganda"]],
	] as const)("memberi nama tombol %s sesuai yang dikerjakan", (kind, expected) => {
		setup({ ...APPROVAL, kind })
		expect(labels()).toEqual(expected)
	})

	it("menyimpan hanya setelah ditekan dan memberi tahu hasilnya", async () => {
		const approved = { ...APPROVAL, status: "approved" }
		recordBodies("post", "/api/approvals/:id/approve", () => HttpResponse.json({ data: approved }))
		const { user, onDecided } = setup()
		expect(onDecided).not.toHaveBeenCalled()
		await user.click(screen.getByRole("button", { name: "Simpan" }))
		await vi.waitFor(() => expect(onDecided).toHaveBeenCalledWith(approved))
	})

	it("tetap menunggu keputusan saat server gagal", async () => {
		mockServerError("post", "/api/approvals/:id/approve")
		const { user, onDecided } = setup()
		await user.click(screen.getByRole("button", { name: "Simpan" }))
		await vi.waitFor(() => expect(screen.getByRole("button", { name: "Simpan" })).toBeEnabled())
		expect(onDecided).not.toHaveBeenCalled()
	})

	it("mengganti tombol dengan satu baris hasil setelah diputuskan", () => {
		setup({ ...APPROVAL, status: "approved" })
		expect(screen.queryByRole("button")).toBeNull()
		expect(screen.getByRole("status")).toHaveTextContent("Coblong disimpan ke daftar incaran")
	})
})
