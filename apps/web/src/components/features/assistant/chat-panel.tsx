import { ScrollLog } from "@web/components/ui"
import type { Approval } from "@web/libs/api"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import type { ChatVariant, OpenMap } from "./chat-context.ts"
import { ChatGreeting } from "./chat-greeting.tsx"
import { Composer } from "./composer.tsx"
import { SuggestionList } from "./suggestion-list.tsx"
import { TurnView } from "./turn-view.tsx"
import { type ChatPanelOptions, useChatPanel } from "./use-chat-panel.ts"

type ChatPanelProps = ChatPanelOptions & {
	variant: ChatVariant
	title: string
	body: string
	placeholder: string
	suggestions: readonly string[]
	known?: readonly Approval[]
	onOpenMap: OpenMap
}

const NONE: readonly Approval[] = []

const WIDTH = "mx-auto w-full max-w-[820px]"

const CONTENT =
	"grid gap-7 px-6 pt-8 pb-6 max-[860px]:px-4 max-[860px]:py-5 group-data-[narrow]/chat:gap-[22px] group-data-[narrow]/chat:px-4 group-data-[narrow]/chat:pt-4 group-data-[narrow]/chat:pb-5"

export function ChatPanel({ known = NONE, ...props }: ChatPanelProps): ReactElement {
	const view = useChatPanel(props)
	const settings = {
		variant: props.variant,
		isGuest: view.isGuest,
		known,
		onOpenMap: props.onOpenMap,
	}

	return (
		<div
			data-narrow={props.variant === "narrow" || undefined}
			className={cn(
				"group/chat relative flex h-full min-h-0 min-w-0 flex-col",
				view.isEmpty && "[justify-content:safe_center] overflow-y-auto",
			)}
		>
			<ScrollLog
				label={ASSISTANT_COPY.logLabel}
				jumpLabel={ASSISTANT_COPY.toBottom}
				startedKey={view.started}
				openedKey={view.opened}
				isBusy={view.busy}
				isResting={view.isEmpty}
				contentClassName={cn(WIDTH, CONTENT, view.isEmpty && "pb-5")}
			>
				{view.isEmpty && (
					<ChatGreeting variant={props.variant} title={props.title} body={props.body} />
				)}
				{view.turns.map((turn) => (
					<TurnView
						key={turn.id}
						turn={turn}
						settings={settings}
						isLast={turn.id === view.lastId}
						canAsk={!view.busy}
						onAsk={view.send}
						onRetry={view.retry}
					/>
				))}
			</ScrollLog>
			<div
				className={cn(
					WIDTH,
					"flex-none px-6 pb-4 max-[860px]:px-3 max-[860px]:pb-3 group-data-[narrow]/chat:px-3 group-data-[narrow]/chat:pb-3",
				)}
			>
				<Composer composer={view.composer} placeholder={props.placeholder} />
				{view.isEmpty && <SuggestionList questions={props.suggestions} onPick={view.send} />}
				<p className="mt-2.5 text-center text-[12px] leading-4 text-text-faint">
					{ASSISTANT_COPY.note}
				</p>
			</div>
		</div>
	)
}
