import { createStore } from "@tanstack/react-store"

export const planDialogStore = createStore<{ isOpen: boolean }>({ isOpen: false })

export function setPlanDialog(isOpen: boolean): void {
	planDialogStore.setState(() => ({ isOpen }))
}
