import { useSelector } from "@tanstack/react-store"
import { OrbFace } from "@web/components/features/orb"
import type { ReactElement } from "react"
import { assistantStore } from "./assistant-store.ts"
import { orbMood } from "./orb-mood.ts"

export function ChatOrb(props: { size: number; className: string }): ReactElement {
	const mood = useSelector(assistantStore, orbMood)
	return (
		<span aria-hidden="true" className={props.className}>
			<OrbFace state={mood} size={props.size} />
		</span>
	)
}
