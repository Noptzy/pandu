import { Button, LinkButton, PlainButton } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { CHAT_COPY } from "../_constants/chat-copy.ts"
import { useConversations } from "../_hooks/use-conversations.ts"
import { useDecided } from "../_hooks/use-decided.ts"

function HistorySection(props: { title: string; children: ReactNode }): ReactElement {
	return (
		<section aria-label={props.title} className="flex-none">
			<h2 className="mb-1.5 px-2.5 text-[13px] leading-5 font-semibold tracking-normal text-text-faint">
				{props.title}
			</h2>
			{props.children}
		</section>
	)
}

export function ChatHistory(props: { onStartOver: () => void }): ReactElement {
	const conversations = useConversations()
	const decided = useDecided()
	return (
		<>
			<Button icon="plus" onPress={props.onStartOver} className="flex-none justify-start">
				{CHAT_COPY.startOver}
			</Button>
			{conversations.hasFailed && (
				<p role="alert" className="px-2.5 text-[13px] leading-[18px] text-text-muted">
					{CHAT_COPY.conversationsFailed}{" "}
					<LinkButton onPress={conversations.retry}>Coba lagi</LinkButton>
				</p>
			)}
			{conversations.rows.length > 0 && (
				<HistorySection title={CHAT_COPY.conversations}>
					<ul className="m-0 grid list-none gap-px p-0">
						{conversations.rows.map((row) => (
							<li key={row.id}>
								<PlainButton
									aria-current={(row.isCurrent && "true") || undefined}
									onPress={() => void conversations.open(row.id)}
									className={cn(
										"grid w-full gap-px rounded-sm px-2.5 py-2 hover:bg-surface-3",
										row.isCurrent && "bg-surface-3",
									)}
								>
									<b className={cn("truncate font-medium", row.isCurrent && "font-semibold")}>
										{row.title}
									</b>
									<small
										className={cn(
											"text-[12px] leading-4 text-text-faint",
											row.isWaiting && "font-semibold text-accent",
										)}
									>
										{row.detail}
									</small>
								</PlainButton>
							</li>
						))}
					</ul>
				</HistorySection>
			)}
			{decided.rows.length > 0 && (
				<HistorySection title={CHAT_COPY.decided}>
					<ul className="m-0 grid list-none gap-2.5 p-0 px-2.5 text-[13px] leading-[18px]">
						{decided.rows.map((row) => (
							<li key={row.id} className="[overflow-wrap:anywhere]">
								{row.title}
								<small className="block text-[12px] text-text-faint">{row.detail}</small>
							</li>
						))}
					</ul>
				</HistorySection>
			)}
		</>
	)
}
