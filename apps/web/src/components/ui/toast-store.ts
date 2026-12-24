import { createStore, useSelector } from "@tanstack/react-store"

export type ToastKind = "success" | "info" | "danger"

export type ToastInput = {
	kind: ToastKind
	title: string
	text?: string
}

export type ToastItem = ToastInput & {
	id: string
	closing: boolean
}

export const MAX_TOASTS = 3
export const TOAST_AUTO_CLOSE_MS = 4200
export const TOAST_FADE_MS = 200

export const toastStore = createStore<{ items: ToastItem[] }>({ items: [] })

const timers = new Map<string, ReturnType<typeof setTimeout>>()
let sequence = 0

function stopTimer(id: string): void {
	clearTimeout(timers.get(id))
	timers.delete(id)
}

function removeToast(id: string): void {
	stopTimer(id)
	toastStore.setState((state) => ({ items: state.items.filter((item) => item.id !== id) }))
}

export function dismissToast(id: string): void {
	const target = toastStore.get().items.find((item) => item.id === id)
	if (!target || target.closing) return
	stopTimer(id)
	toastStore.setState((state) => ({
		items: state.items.map((item) => (item.id === id ? { ...item, closing: true } : item)),
	}))
	timers.set(
		id,
		setTimeout(() => removeToast(id), TOAST_FADE_MS),
	)
}

export function pushToast(input: ToastInput): string {
	sequence += 1
	const id = `toast-${sequence}`
	const queue = [...toastStore.get().items, { ...input, id, closing: false }]
	for (const dropped of queue.slice(0, -MAX_TOASTS)) stopTimer(dropped.id)
	toastStore.setState(() => ({ items: queue.slice(-MAX_TOASTS) }))
	if (input.kind !== "danger") {
		timers.set(
			id,
			setTimeout(() => dismissToast(id), TOAST_AUTO_CLOSE_MS),
		)
	}
	return id
}

export function clearToasts(): void {
	for (const id of [...timers.keys()]) stopTimer(id)
	toastStore.setState(() => ({ items: [] }))
}

export function useToasts(): { items: ToastItem[]; dismiss: (id: string) => void } {
	return { items: useSelector(toastStore, (state) => state.items), dismiss: dismissToast }
}
