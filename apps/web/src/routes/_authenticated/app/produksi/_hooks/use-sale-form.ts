import { pushToast } from "@web/components/ui"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { useKeepDraft, useRestoredDraft } from "@web/libs/auth"
import { useRef } from "react"
import type { MenuItem } from "../_apis/menu.ts"
import { useCreateSale } from "../_apis/sales.ts"
import { feedbackOf } from "../_data/form-feedback-of.ts"
import { jakartaDay } from "../_data/format.ts"
import {
	emptySale,
	SALE_FIELDS,
	saleSchema,
	suggestedRevenue,
	toSalePayload,
} from "../_schema/sale.ts"

export function useSaleForm(menu: readonly MenuItem[], onSaved: () => void) {
	const create = useCreateSale()
	const today = jakartaDay()
	const draft = useRestoredDraft<ReturnType<typeof emptySale>>("sale")
	const isRevenueTyped = useRef(Boolean(draft?.revenue))
	const schema = saleSchema(today)
	const form = useAppForm({
		defaultValues: draft ?? emptySale(today),
		validators: { onChange: schema, onSubmit: schema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, SALE_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			try {
				const sale = await create.mutateAsync(toSalePayload(value))
				pushToast({ kind: "success", title: `Penjualan ${sale.productName} dicatat` })
				onSaved()
			} catch (error) {
				const feedback = feedbackOf(error, SALE_FIELDS)
				applyServerFeedback(formApi, feedback, SALE_FIELDS)
				pushToast({
					kind: "danger",
					title: "Penjualan belum tersimpan",
					text: feedback.message ?? Object.values(feedback.fields)[0],
				})
			}
		},
	})
	useKeepDraft("sale", () => form.state.values)
	const fillRevenue = (menuItemId: string, quantity: string) => {
		if (isRevenueTyped.current) return
		const price = menu.find((item) => item.id === menuItemId)?.price
		form.setFieldValue("revenue", suggestedRevenue(price, quantity))
	}
	return {
		form,
		today,
		options: menu.map((item) => ({ id: item.id, label: item.name })),
		changeMenu: (menuItemId: string) => {
			fillRevenue(menuItemId, form.getFieldValue("quantity"))
		},
		changeQuantity: (quantity: string) => {
			fillRevenue(form.getFieldValue("menuItemId"), quantity)
		},
		typeRevenue: (revenue: string) => {
			isRevenueTyped.current = revenue !== ""
		},
	}
}
