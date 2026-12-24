import { Icon } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"

type PermissionBoxProps = {
	label: string
	className?: string
	title: string
	text: string
	details?: ReactNode
	children: ReactNode
}

type PermissionResultProps = {
	isDone: boolean
	lead: string
	rest: string
}

export function PermissionBox(props: PermissionBoxProps): ReactElement {
	return (
		<section
			aria-label={props.label}
			className={cn(
				"rounded-lg border border-accent-line bg-accent-soft p-4 [transition:opacity_240ms_var(--ease-out),translate_240ms_var(--ease-out)] [overflow-wrap:anywhere] starting:translate-y-2 starting:opacity-0",
				props.className,
			)}
		>
			<h4 className="text-[15px] leading-[22px]">{props.title}</h4>
			<p className="mt-0.5 text-[14px] leading-[21px] text-text-muted">{props.text}</p>
			{props.details}
			<div className="mt-3.5 flex flex-wrap justify-end gap-2">{props.children}</div>
		</section>
	)
}

export function PermissionResult(props: PermissionResultProps): ReactElement {
	return (
		<p
			role="status"
			className="flex items-center gap-2 text-[14px] leading-5 text-text-muted [overflow-wrap:anywhere]"
		>
			{props.isDone && <Icon name="check" className="text-success" />}
			{!props.isDone && <Icon name="x" className="text-text-faint" />}
			<span>
				{props.lead && <b className="font-semibold text-text">{props.lead}</b>}
				{props.rest}
			</span>
		</p>
	)
}
