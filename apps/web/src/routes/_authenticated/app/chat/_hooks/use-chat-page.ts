import { getRouteApi } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import {
	type AssistantMapEffect,
	dashboardSuggestions,
	resetAssistant,
} from "@web/components/features/assistant"
import { useSession } from "@web/libs/auth"
import { STAGE } from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { useRef } from "react"
import { useBusinessArea } from "../../_hooks/use-business-area.ts"
import { CHAT_COPY } from "../_constants/chat-copy.ts"
import { toMapSearch } from "../_data/map-search.ts"
import { chatPageActions, chatPageStore, selectHistoryOpen } from "../_stores/chat-page-store.ts"
import { useDecided } from "./use-decided.ts"

const chatRoute = getRouteApi("/_authenticated/app/chat")

export function useChatPage() {
	const navigate = chatRoute.useNavigate()
	const forwarded = chatRoute.useSearch().tanya
	const session = useSession()
	const { decided } = useDecided()
	const { business, profile } = useBusinessArea()
	const historyOpen = useSelector(chatPageStore, selectHistoryOpen)
	const inputRef = useRef<HTMLTextAreaElement>(null)
	const name = session.data?.user.firstName.trim() ?? ""

	return {
		forwarded,
		inputRef,
		known: decided,
		profile: profile === "eatery" ? ("makan" as const) : ("kopi" as const),
		title: `${CHAT_COPY.greeting}${name && `, ${name}`}?`,
		suggestions: dashboardSuggestions(business.data?.stage === STAGE.running),
		historyOpen,
		setHistoryOpen: chatPageActions.setHistoryOpen,
		clearForwarded: () => {
			void navigate({ search: {}, replace: true })
		},
		startOver: () => {
			resetAssistant()
			chatPageActions.setHistoryOpen(false)
			inputRef.current?.focus()
		},
		openMap: (effect: AssistantMapEffect) => {
			if (effect.compare.length > 1) mapActions.setCompare(effect.compare)
			void navigate({ to: "/app/peta", search: toMapSearch(effect) })
		},
	}
}
