import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"
import { Icon } from "./icon.tsx"
import { PlainButton } from "./plain-button.tsx"
import { useScrollLog } from "./use-scroll-log.ts"

type ScrollLogProps = {
	label: string
	jumpLabel: string
	startedKey: number
	openedKey: number
	isBusy: boolean
	isResting: boolean
	contentClassName?: string
	children: ReactNode
}

export function ScrollLog(props: ScrollLogProps): ReactElement {
	const view = useScrollLog(props.startedKey, props.openedKey)
	return (
		<>
			<div
				ref={view.areaRef}
				data-scroll-area=""
				onScroll={view.onScroll}
				className={cn(
					"min-h-0 flex-1 overflow-y-auto overscroll-contain",
					props.isResting && "flex-none overflow-visible",
				)}
			>
				<div
					ref={view.contentRef}
					role="log"
					aria-label={props.label}
					aria-busy={props.isBusy}
					className={props.contentClassName}
				>
					{props.children}
				</div>
			</div>
			{view.isFar && !props.isResting && (
				<PlainButton
					aria-label={props.jumpLabel}
					onPress={view.jumpToEnd}
					className="absolute bottom-28 left-1/2 z-[3] grid size-9 -translate-x-1/2 place-items-center rounded-full border border-solid border-border-strong bg-surface shadow-[0_4px_16px_var(--shade-2)] [transition:opacity_160ms_var(--ease-out),translate_160ms_var(--ease-out)] starting:translate-y-1.5 starting:opacity-0 pointer-coarse:before:absolute pointer-coarse:before:-inset-1"
				>
					<Icon name="down" />
				</PlainButton>
			)}
		</>
	)
}
