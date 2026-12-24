import { useStore } from "@tanstack/react-form"
import { pushToast } from "@web/components/ui"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { useKeepDraft, useRestoredDraft } from "@web/libs/auth"
import { useState } from "react"
import { type MenuItem, useSaveMenu } from "../_apis/menu.ts"
import { feedbackOf } from "../_data/form-feedback-of.ts"
import { menuReviewRows } from "../_data/menu-review.ts"
import { MENU_FIELDS, menuFormValues, menuSchema, toMenuPayload } from "../_schema/menu.ts"

export function useMenuForm(item: MenuItem | null, onSaved: () => void) {
	const save = useSaveMenu()
	const [step, setStep] = useState<"fill" | "review">("fill")
	const draftName = `menu:${item?.id ?? "new"}`
	const draft = useRestoredDraft<ReturnType<typeof menuFormValues>>(draftName)
	const form = useAppForm({
		defaultValues: draft ?? menuFormValues(item),
		validators: { onChange: menuSchema, onSubmit: menuSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, MENU_FIELDS),
		onSubmit: () => setStep("review"),
	})
	const values = useStore(form.store, (state) => state.values)
	useKeepDraft(draftName, () => values)
	const isUnchanged =
		item !== null &&
		JSON.stringify(toMenuPayload(values)) === JSON.stringify(toMenuPayload(menuFormValues(item)))
	const confirm = async () => {
		if (save.isPending) return
		const payload = toMenuPayload(values)
		try {
			await save.mutateAsync({ id: item?.id ?? null, payload })
			pushToast({
				kind: "success",
				title: `${payload.name} ${item ? "diperbarui" : "ditambahkan"}`,
				text: item ? undefined : "Ikut dihitung setelah ada data penjualannya",
			})
			onSaved()
		} catch (error) {
			const feedback = feedbackOf(error, MENU_FIELDS)
			pushToast({
				kind: "danger",
				title: "Menu belum tersimpan",
				text: feedback.message ?? Object.values(feedback.fields)[0],
			})
			setStep("fill")
			setTimeout(() => applyServerFeedback(form, feedback, MENU_FIELDS), 0)
		}
	}
	return {
		form,
		isUnchanged,
		isReview: step === "review",
		title: item ? `Ubah ${item.name}` : "Tambah menu",
		stepText:
			step === "fill"
				? "Langkah 1 dari 2, isi data menu"
				: "Langkah 2 dari 2, periksa sebelum menyimpan",
		rows: menuReviewRows(values),
		isSaving: save.isPending,
		back: () => setStep("fill"),
		confirm: () => void confirm(),
	}
}

export type MenuFormModel = ReturnType<typeof useMenuForm>
