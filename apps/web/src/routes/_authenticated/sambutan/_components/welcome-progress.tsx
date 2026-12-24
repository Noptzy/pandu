import { LinkButton } from "@web/components/ui"
import type { ReactElement } from "react"
import { useWelcomeProgress } from "../_hooks/use-welcome-progress.ts"

export function WelcomeProgress(): ReactElement {
	const view = useWelcomeProgress()
	return (
		<>
			<div className="flex items-center justify-between gap-4 text-text-muted">
				<p>
					<b className="mr-1.5 font-semibold text-text">{view.label}</b> <span>{view.name}</span>
				</p>
				{view.canSkip && (
					<LinkButton
						aria-label={view.skipLabel}
						isDisabled={view.isSubmitting}
						onPress={view.skip}
					>
						{view.skipText}
					</LinkButton>
				)}
			</div>
			<div aria-hidden="true" className="mt-2.5 mb-9 grid grid-cols-3 gap-1.5 max-[640px]:mb-6">
				{view.bars.map((bar) => (
					<i
						key={bar.id}
						data-on={bar.on || undefined}
						className="relative h-1 overflow-hidden rounded-[2px] bg-surface-3 after:absolute after:inset-0 after:origin-left after:scale-x-0 after:bg-accent after:[transition:scale_280ms_var(--ease-out)] data-[on]:after:scale-x-100 motion-reduce:after:transition-none"
					/>
				))}
			</div>
			<p role="status" className="sr-only">
				{view.status}
			</p>
		</>
	)
}
