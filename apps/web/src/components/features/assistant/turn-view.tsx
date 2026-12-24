import { LinkButton } from "@web/components/ui"
import type { ReactElement } from "react"
import { AnswerBody } from "./answer-body.tsx"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import type { Turn } from "./assistant-turns.ts"
import type { ChatSettings, ChatVariant } from "./chat-context.ts"
import { ChatOrb } from "./chat-orb.tsx"
import { SuggestionList } from "./suggestion-list.tsx"
import { useFollowUps } from "./use-follow-ups.ts"

type TurnViewProps = {
	turn: Turn
	settings: ChatSettings
	isLast: boolean
	canAsk: boolean
	onAsk: (question: string) => void
	onRetry: (turnId: number, question: string) => void
}

const ORB_SIZE: Record<ChatVariant, number> = { page: 36, narrow: 32, plain: 36 }

const ANSWER =
	"relative grid min-w-0 gap-3.5 pl-[50px] text-[15px] leading-6 max-[860px]:pl-0 group-data-[narrow]/chat:pl-0 group-data-[narrow]/chat:text-[14px] group-data-[narrow]/chat:leading-[21px]"

const ORB =
	"absolute -top-1.5 left-0 max-[860px]:relative max-[860px]:top-0 max-[860px]:-left-0.5 group-data-[narrow]/chat:relative group-data-[narrow]/chat:top-0 group-data-[narrow]/chat:-left-0.5"

export function TurnView(props: TurnViewProps): ReactElement {
	const turn = props.turn
	const followUps = useFollowUps(turn, props.settings)
	return (
		<>
			<p
				data-scroll-anchor=""
				className="max-w-[80%] justify-self-end rounded-[18px_18px_4px_18px] bg-accent px-4 py-2.5 text-[15px] leading-[23px] whitespace-pre-wrap text-accent-fg [overflow-wrap:anywhere] group-data-[narrow]/chat:text-[14px] group-data-[narrow]/chat:leading-[21px]"
			>
				{turn.question}
			</p>
			<div className={ANSWER}>
				{props.isLast && <ChatOrb size={ORB_SIZE[props.settings.variant]} className={ORB} />}
				<AnswerBody turn={turn} settings={props.settings} />
				{turn.failure && (
					<div
						role="alert"
						className="flex flex-wrap items-center gap-x-3.5 gap-y-2 text-[14px] text-text-muted"
					>
						{turn.failure}
						<LinkButton
							isDisabled={!props.canAsk}
							onPress={() => props.onRetry(turn.id, turn.question)}
						>
							{ASSISTANT_COPY.retry}
						</LinkButton>
					</div>
				)}
				{props.isLast && props.canAsk && turn.answer && followUps.length > 0 && (
					<SuggestionList questions={followUps} onPick={props.onAsk} className="-mt-1" />
				)}
			</div>
		</>
	)
}
