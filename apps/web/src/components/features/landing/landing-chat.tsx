import { ChatPanel } from "@web/components/features/assistant"
import type { ReactElement } from "react"
import { useLandingChat } from "./use-landing-chat.ts"

const NO_SUGGESTIONS: readonly string[] = []

export default function LandingChat(): ReactElement {
	const view = useLandingChat()
	return (
		<ChatPanel
			variant="plain"
			profile="kopi"
			title="Lagi cari tempat di mana?"
			body="Sebut nama kecamatannya, nanti kubandingkan."
			placeholder="Tanya soal lokasi di Bandung"
			suggestions={NO_SUGGESTIONS}
			forwarded={view.question}
			onForwarded={view.clearQuestion}
			onOpenMap={view.openMap}
		/>
	)
}
