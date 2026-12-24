import { useIsMutating } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { authKeys, useSession } from "@web/libs/auth"
import { deleteTitle } from "../_constants/settings-copy.ts"
import {
	closeDeleteDialog,
	deleteDialogStore,
	openDeleteDialog,
} from "../_stores/delete-dialog-store.ts"

export function useDeleteDialog() {
	const isOpen = useSelector(deleteDialogStore, (state) => state.isOpen)
	const businessName = useSession().data?.business.name ?? ""
	const isDeleting = useIsMutating({ mutationKey: authKeys.deleteBusiness }) > 0
	return {
		isOpen,
		businessName,
		title: deleteTitle(businessName),
		open: openDeleteDialog,
		setOpen: (next: boolean) => {
			if (next) openDeleteDialog()
			else if (!isDeleting) closeDeleteDialog()
		},
	}
}
