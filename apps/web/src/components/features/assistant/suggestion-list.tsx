import { Icon, PlainButton } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

type SuggestionListProps = {
	questions: readonly string[]
	onPick: (question: string) => void
	className?: string
}

export function SuggestionList(props: SuggestionListProps): ReactElement {
	return (
		<ul className={cn("m-0 mt-3.5 grid list-none gap-1.5 p-0", props.className)}>
			{props.questions.map((question) => (
				<li key={question}>
					<PlainButton
						onPress={() => props.onPick(question)}
						className="group/pick flex w-full items-center justify-between gap-4 rounded-md bg-accent-soft px-3.5 py-[11px] text-[14px] leading-5 font-medium [transition:background-color_160ms_ease,scale_140ms_var(--ease-out)] hover:bg-accent-line active:scale-[.985] motion-reduce:active:scale-100"
					>
						<span className="min-w-0 [overflow-wrap:anywhere]">{question}</span>
						<Icon
							name="right"
							className="text-accent [transition:translate_160ms_var(--ease-out)] group-hover/pick:translate-x-[3px]"
						/>
					</PlainButton>
				</li>
			))}
		</ul>
	)
}
