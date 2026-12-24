import type { ReactElement } from "react"
import type { ChatVariant } from "./chat-context.ts"
import { ChatOrb } from "./chat-orb.tsx"

type ChatGreetingProps = {
	variant: ChatVariant
	title: string
	body: string
}

const ORB_SIZE: Record<ChatVariant, number> = { page: 84, narrow: 60, plain: 84 }

export function ChatGreeting(props: ChatGreetingProps): ReactElement {
	return (
		<div>
			<ChatOrb size={ORB_SIZE[props.variant]} className="mb-4 -ml-1 block" />
			<h2 className="text-[30px] leading-[38px] font-semibold tracking-[-.022em] [overflow-wrap:anywhere] max-[860px]:text-[25px] max-[860px]:leading-8 group-data-[narrow]/chat:text-[21px] group-data-[narrow]/chat:leading-7">
				{props.title}
			</h2>
			<p className="mt-1.5 text-[15px] leading-[23px] text-text-muted group-data-[narrow]/chat:text-[14px] group-data-[narrow]/chat:leading-[21px]">
				{props.body}
			</p>
		</div>
	)
}
