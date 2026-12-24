import { createFileRoute } from "@tanstack/react-router"
import { ChatPanel } from "@web/components/features/assistant"
import { Button, SideDrawer } from "@web/components/ui"
import type { ReactElement } from "react"
import { ChatHistory } from "./chat/_components/chat-history.tsx"
import { CHAT_COPY } from "./chat/_constants/chat-copy.ts"
import { openWaitingConversation } from "./chat/_data/open-waiting.ts"
import { useChatPage } from "./chat/_hooks/use-chat-page.ts"
import { chatSearchSchema } from "./chat/_schema/chat-search.ts"

export const Route = createFileRoute("/_authenticated/app/chat")({
	validateSearch: chatSearchSchema,
	onEnter: (match) => {
		if (!match.search.tanya) void openWaitingConversation(match.context.queryClient)
	},
	component: ChatPage,
})

function ChatPage(): ReactElement {
	const view = useChatPage()

	return (
		<div className="h-dvh max-[860px]:h-[calc(100dvh-120px)]">
			<aside
				aria-label={CHAT_COPY.history}
				className="fixed top-[260px] bottom-[76px] left-0 z-[33] flex w-[235px] flex-col gap-5 overflow-y-auto px-3 pb-3 max-[860px]:hidden"
			>
				<ChatHistory onStartOver={view.startOver} />
			</aside>
			<SideDrawer
				label={CHAT_COPY.history}
				isOpen={view.historyOpen}
				onOpenChange={view.setHistoryOpen}
			>
				<ChatHistory onStartOver={view.startOver} />
			</SideDrawer>
			<section
				aria-label={CHAT_COPY.region}
				className="relative h-full min-h-0 min-w-0 max-[860px]:grid max-[860px]:grid-rows-[auto_minmax(0,1fr)]"
			>
				<div className="hidden justify-between border-b border-border px-2 py-1.5 max-[860px]:flex">
					<Button variant="ghost" size="sm" icon="chat" onPress={() => view.setHistoryOpen(true)}>
						{CHAT_COPY.openHistory}
					</Button>
					<Button variant="ghost" size="sm" icon="plus" onPress={view.startOver}>
						{CHAT_COPY.startOverShort}
					</Button>
				</div>
				<ChatPanel
					variant="page"
					profile={view.profile}
					title={view.title}
					body={CHAT_COPY.body}
					placeholder={CHAT_COPY.placeholder}
					suggestions={view.suggestions}
					known={view.known}
					forwarded={view.forwarded}
					forwardedStartsOver
					onForwarded={view.clearForwarded}
					inputRef={view.inputRef}
					onOpenMap={view.openMap}
				/>
			</section>
		</div>
	)
}
