import { createStore } from "@tanstack/react-store"

export const duplicateStore = createStore<{ ignored: number }>({ ignored: 0 })

export function ignoreDuplicates(count: number): void {
	duplicateStore.setState(() => ({ ignored: count }))
}
