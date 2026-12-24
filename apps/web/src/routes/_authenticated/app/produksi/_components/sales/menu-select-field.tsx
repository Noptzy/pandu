import { Select, type SelectItem } from "@web/components/ui"
import { useFieldContext, useFieldView } from "@web/components/ui/form"
import type { ReactElement } from "react"

export function MenuSelectField(props: { items: SelectItem[] }): ReactElement {
	const field = useFieldContext<string>()
	const view = useFieldView()
	return (
		<Select
			label="Menu yang terjual"
			name={field.name}
			items={props.items}
			value={field.state.value || null}
			onChange={field.handleChange}
			placeholder="Pilih menu"
			error={view.error}
		/>
	)
}
