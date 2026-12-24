import { Icon, PlainButton, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import type { WorkView } from "./work-view.ts"

export function WorkLine(props: { work: WorkView; onToggle: () => void }): ReactElement {
	const work = props.work
	return (
		<div className="max-w-full justify-self-start">
			<PlainButton
				aria-expanded={work.isOpen}
				onPress={props.onToggle}
				className="group/work inline-flex max-w-full items-center gap-2 py-0.5 text-[14px] leading-5 text-text-faint [transition:color_160ms_ease] hover:text-text pointer-coarse:before:absolute pointer-coarse:before:inset-x-0 pointer-coarse:before:-inset-y-2.5"
			>
				{work.isRunning && (
					<Spinner className="size-3.5 border-border-strong border-t-accent border-r-border-strong" />
				)}
				<span role={(work.isRunning && "status") || undefined}>{work.label}</span>
				<Icon
					name="right"
					size={14}
					className="[transition:rotate_200ms_var(--ease-out)] group-aria-expanded/work:rotate-90"
				/>
			</PlainButton>
			{work.isOpen && work.steps.length > 0 && (
				<ol className="m-0 mt-2.5 ml-1.5 grid list-none gap-2 border-l border-border-strong p-0 pl-4 text-[14px] leading-5">
					{work.steps.map((step) => (
						<li key={step.id} data-state={step.state} className="[overflow-wrap:anywhere]">
							<b className="block font-medium text-text-muted">{step.title}</b>
							<span className="text-text-faint">{step.detail}</span>
						</li>
					))}
				</ol>
			)}
		</div>
	)
}
