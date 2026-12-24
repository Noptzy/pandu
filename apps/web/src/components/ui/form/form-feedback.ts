import { pushToast } from "../toast-store.ts"

export type ServerFeedback = {
	fields: Readonly<Record<string, string>>
	message: string | null
}

type ErrorSink = {
	setErrorMap: (map: {
		onSubmit: { form: string | undefined; fields: Record<string, string> }
	}) => void
}

type MetaSource = {
	state: { fieldMeta: Readonly<Record<string, { errors: readonly unknown[] } | undefined>> }
}

export const INVALID_FIELDS_HINT =
	"Keterangan merah di bawah tiap isian menjelaskan yang perlu diperbaiki"

export function focusField(name: string): void {
	document.querySelector<HTMLElement>(`[name="${name}"]`)?.focus()
}

export function invalidFieldNames(form: MetaSource, order: readonly string[]): string[] {
	return order.filter((name) => (form.state.fieldMeta[name]?.errors.length ?? 0) > 0)
}

export function reportInvalidFields(form: MetaSource, order: readonly string[]): void {
	const invalid = invalidFieldNames(form, order)
	const [first] = invalid
	if (!first) return
	pushToast({ kind: "danger", title: `Periksa ${invalid.length} isian`, text: INVALID_FIELDS_HINT })
	focusField(first)
}

export function applyServerFeedback(
	form: ErrorSink,
	feedback: ServerFeedback,
	order: readonly string[],
): void {
	form.setErrorMap({
		onSubmit: { form: feedback.message ?? undefined, fields: { ...feedback.fields } },
	})
	const first = order.find((name) => feedback.fields[name])
	if (first) focusField(first)
}
