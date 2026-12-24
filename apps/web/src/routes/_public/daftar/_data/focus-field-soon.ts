import { focusField } from "@web/components/ui/form"

export function focusFieldSoon(name: string): void {
	setTimeout(() => focusField(name), 0)
}
