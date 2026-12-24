import { createStore } from "@tanstack/react-store"

export const deleteDialogStore = createStore<{ isOpen: boolean }>({ isOpen: false })

export function openDeleteDialog(): void {
	deleteDialogStore.setState(() => ({ isOpen: true }))
}

export function closeDeleteDialog(): void {
	deleteDialogStore.setState(() => ({ isOpen: false }))
}
