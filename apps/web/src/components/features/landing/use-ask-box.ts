import { useNavigate } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import type { OrbFaceProps } from "@web/components/features/orb"
import { useRasa } from "@web/libs/dialkit"
import type { FormEvent, KeyboardEvent } from "react"
import { ASK_MAX_LENGTH, normalizeQuestion } from "./ask-question.ts"
import { landingActions, landingStore } from "./landing-store.ts"

export const ASK_ORB_SIZE = 40

export function useAskBox() {
	const navigate = useNavigate()
	const draft = useSelector(landingStore, (state) => state.draft)
	const orb = useSelector(landingStore, (state) => state.orb)
	const colors = useRasa().orb
	const question = normalizeQuestion(draft)

	const send = () => {
		if (question) void navigate({ to: "/peta", search: { tanya: question } })
	}

	const orbProps: OrbFaceProps = {
		state: orb,
		size: ASK_ORB_SIZE,
		gaze: true,
		balance: colors.seimbang,
		colors: { body: colors.tubuh, edge: colors.tepi, feature: colors.mata },
	}

	return {
		draft,
		orbProps,
		maxLength: ASK_MAX_LENGTH,
		canSend: question.length > 0,
		write: landingActions.write,
		focus: () => landingActions.setOrb("listening"),
		blur: () => landingActions.setOrb("idle"),
		pressKey: (event: KeyboardEvent) => {
			if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return
			event.preventDefault()
			send()
		},
		submit: (event: FormEvent) => {
			event.preventDefault()
			send()
		},
	}
}
