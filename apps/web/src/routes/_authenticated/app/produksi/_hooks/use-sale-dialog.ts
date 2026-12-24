import { useState } from "react"

export function useSaleDialog() {
	const [isOpen, setOpen] = useState(false)
	return { isOpen, open: () => setOpen(true), close: () => setOpen(false) }
}
