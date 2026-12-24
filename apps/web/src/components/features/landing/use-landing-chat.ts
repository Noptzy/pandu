import { useNavigate } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import { landingActions, landingStore } from "./landing-store.ts"

export function useLandingChat() {
	const navigate = useNavigate()
	return {
		question: useSelector(landingStore, (state) => state.question),
		clearQuestion: () => landingActions.ask(undefined),
		openMap: () => {
			void navigate({ to: "/peta" })
		},
	}
}
