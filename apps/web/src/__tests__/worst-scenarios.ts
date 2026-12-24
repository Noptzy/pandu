import { act, waitFor } from "@testing-library/react"
import { useApprovalCard } from "@web/components/features/approval/use-approval-card.ts"
import { useDeleteForm } from "@web/routes/_authenticated/app/pengaturan/_hooks/use-delete-form.ts"
import { useProfileForm } from "@web/routes/_authenticated/app/pengaturan/_hooks/use-profile-form.ts"
import { useRemoveDialog } from "@web/routes/_authenticated/app/peta/_hooks/use-remove-dialog.ts"
import { dashboardActions } from "@web/routes/_authenticated/app/peta/_stores/dashboard-store.ts"
import {
	mockPriority,
	mockWeights,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { useDuplicateGate } from "@web/routes/_authenticated/app/produksi/_hooks/use-duplicate-gate.ts"
import { useMenuDelete } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-delete.ts"
import { useMenuForm } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-form.ts"
import { useSaleForm } from "@web/routes/_authenticated/app/produksi/_hooks/use-sale-form.ts"
import { useSalesImport } from "@web/routes/_authenticated/app/produksi/_hooks/use-sales-import.ts"
import { useTakePlan } from "@web/routes/_authenticated/app/produksi/_hooks/use-take-plan.ts"
import { useWeights } from "@web/routes/_authenticated/app/produksi/_hooks/use-weights.ts"
import { apiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import {
	IMPORT_PREVIEW,
	menuItem,
	REMOVAL_APPROVAL,
	sale,
} from "@web/test-utils/kitchen-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { expect } from "vitest"

type Method = "post" | "put" | "patch" | "delete"

export type Scenario = {
	name: string
	method: Method
	path: string
	mount: () => Promise<{ send: () => void; busy?: () => boolean; formErrors?: () => unknown }>
}

async function mounted<T>(useHook: () => T) {
	return mountHook(useHook, createTestQueryClient())
}

export const BUTTON_ACTIONS: Scenario[] = [
	{
		name: "setujui permintaan asisten",
		method: "post",
		path: "/api/approvals/:id/approve",
		mount: async () => {
			const hook = await mounted(() => useApprovalCard(REMOVAL_APPROVAL))
			return { send: () => hook.value().approve(), busy: () => hook.value().isApproving }
		},
	},
	{
		name: "hapus incaran",
		method: "delete",
		path: "/api/watchlist/:id",
		mount: async () => {
			dashboardActions.askRemoval({ id: "item-1", areaName: "Coblong" })
			const hook = await mounted(useRemoveDialog)
			return { send: () => hook.value().confirm(), busy: () => hook.value().isPending }
		},
	},
	{
		name: "simpan menu",
		method: "patch",
		path: "/api/menu/:id",
		mount: async () => {
			const hook = await mounted(() => useMenuForm(menuItem(), () => undefined))
			return { send: () => hook.value().confirm(), busy: () => hook.value().isSaving }
		},
	},
	{
		name: "hapus menu",
		method: "delete",
		path: "/api/menu/:id",
		mount: async () => {
			const hook = await mounted(() => useMenuDelete(menuItem(), () => undefined))
			return { send: () => hook.value().confirm(), busy: () => hook.value().isDeleting }
		},
	},
	{
		name: "hapus penjualan ganda",
		method: "post",
		path: "/api/sales/duplicates/removal-request",
		mount: async () => {
			apiServer.use(
				http.get("/api/sales/duplicates", () =>
					HttpResponse.json({ data: { count: 1, rows: [sale()] } }),
				),
			)
			const hook = await mounted(useDuplicateGate)
			await waitFor(() => expect(hook.value().gate).not.toBeNull())
			return { send: () => hook.value().remove(), busy: () => hook.value().isRemoving }
		},
	},
	{
		name: "pakai rencana produksi",
		method: "post",
		path: "/api/production/plan",
		mount: async () => {
			mockPriority()
			const hook = await mounted(useTakePlan)
			await waitFor(() => expect(hook.value().isReady).toBe(true))
			return { send: () => hook.value().take(), busy: () => hook.value().isSending }
		},
	},
	{
		name: "simpan bobot",
		method: "put",
		path: "/api/production/weights",
		mount: async () => {
			mockPriority()
			mockWeights()
			const hook = await mounted(useWeights)
			await waitFor(() => expect(hook.value().isReady).toBe(true))
			act(() => hook.value().choose("untung"))
			return { send: () => hook.value().submit(), busy: () => hook.value().isSaving }
		},
	},
	{
		name: "simpan hasil impor",
		method: "post",
		path: "/api/sales/import",
		mount: async () => {
			apiServer.use(
				http.post("/api/sales/import/preview", () => HttpResponse.json({ data: IMPORT_PREVIEW })),
			)
			const hook = await mounted(useSalesImport)
			act(() => hook.value().pick(new File(["a,b"], "jual.csv")))
			await waitFor(() => expect(hook.value().view).not.toBeNull())
			return { send: () => hook.value().save(), busy: () => hook.value().isSaving }
		},
	},
]

export const FORM_ACTIONS: Scenario[] = [
	{
		name: "catat penjualan",
		method: "post",
		path: "/api/sales",
		mount: async () => {
			const hook = await mounted(() => useSaleForm([menuItem()], () => undefined))
			act(() => {
				hook.value().form.setFieldValue("menuItemId", "menu-1")
				hook.value().form.setFieldValue("quantity", "2")
				hook.value().form.setFieldValue("revenue", "44000")
			})
			return {
				send: () => void hook.value().form.handleSubmit(),
				formErrors: () => hook.value().form.state.errorMap,
			}
		},
	},
	{
		name: "simpan profil usaha",
		method: "put",
		path: "/api/business",
		mount: async () => {
			const hook = await mounted(() => useProfileForm(SAVED_BUSINESS))
			act(() => hook.value().form.setFieldValue("name", "Kopi Fajar"))
			return {
				send: () => void hook.value().form.handleSubmit(),
				formErrors: () => hook.value().form.state.errorMap,
			}
		},
	},
	{
		name: "hapus usaha",
		method: "delete",
		path: "/api/business",
		mount: async () => {
			const hook = await mounted(() => useDeleteForm("Kopi Senja"))
			act(() => hook.value().form.setFieldValue("confirmName", "Kopi Senja"))
			return {
				send: () => void hook.value().form.handleSubmit(),
				formErrors: () => hook.value().form.state.errorMap,
			}
		},
	},
]
