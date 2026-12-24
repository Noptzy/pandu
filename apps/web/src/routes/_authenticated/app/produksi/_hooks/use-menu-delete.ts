import { pushToast } from "@web/components/ui"
import { toUserMessage } from "@web/libs/api"
import { type MenuItem, useDeleteMenu } from "../_apis/menu.ts"
import { formatCount } from "../_data/format.ts"

function lossOf(item: MenuItem): string {
	const recent =
		item.salesCount > 0 ? ` (${formatCount(item.salesCount)} catatan dalam 30 hari terakhir)` : ""
	return `Semua catatan penjualan ${item.name} ikut terhapus${recent} dan tidak bisa dikembalikan.`
}

export function useMenuDelete(item: MenuItem, onClose: () => void) {
	const remove = useDeleteMenu()
	return {
		title: `Hapus ${item.name}?`,
		warning: lossOf(item),
		isDeleting: remove.isPending,
		changeOpen: (isOpen: boolean) => {
			if (!isOpen && !remove.isPending) onClose()
		},
		confirm: () => {
			if (remove.isPending) return
			remove.mutate(item.id, {
				onSuccess: () => {
					pushToast({ kind: "success", title: `${item.name} dihapus` })
					onClose()
				},
				onError: (error) =>
					pushToast({ kind: "danger", title: "Menu belum dihapus", text: toUserMessage(error) }),
			})
		},
	}
}
