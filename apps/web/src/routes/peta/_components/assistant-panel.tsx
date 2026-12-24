import { ChatPanel } from "@web/components/features/assistant"
import type { ReactElement } from "react"
import { useAssistantPanel } from "../_hooks/use-assistant-panel.ts"

export function AssistantPanel(): ReactElement {
	const view = useAssistantPanel()

	return (
		<ChatPanel
			variant="narrow"
			profile={view.profile}
			title={view.title}
			body={view.body}
			placeholder={view.placeholder}
			suggestions={view.suggestions}
			forwarded={view.forwarded}
			onForwarded={view.clearForwarded}
			onAsked={view.onAsked}
			onOpenMap={view.openMap}
		/>
	)
}
