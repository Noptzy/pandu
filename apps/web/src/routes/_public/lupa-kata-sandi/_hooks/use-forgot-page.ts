import { useSelector } from "@tanstack/react-store"
import { editForgotEmail, forgotStore } from "../_stores/forgot-store.ts"

export function useForgotPage() {
	const sent = useSelector(forgotStore, (state) => state.sent)
	const email = useSelector(forgotStore, (state) => state.email)
	return { sent, email, editEmail: editForgotEmail }
}
