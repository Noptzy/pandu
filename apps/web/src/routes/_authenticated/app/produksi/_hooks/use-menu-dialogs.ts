import { useState } from "react"
import type { MenuItem } from "../_apis/menu.ts"

type MenuDialog =
	{ kind: "form"; item: MenuItem | null } | { kind: "delete"; item: MenuItem } | null

export function useMenuDialogs() {
	const [dialog, setDialog] = useState<MenuDialog>(null)
	return {
		dialog,
		add: () => setDialog({ kind: "form", item: null }),
		edit: (item: MenuItem) => setDialog({ kind: "form", item }),
		remove: (item: MenuItem) => setDialog({ kind: "delete", item }),
		close: () => setDialog(null),
	}
}

export type MenuDialogs = ReturnType<typeof useMenuDialogs>
