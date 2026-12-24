import { cn } from "@web/libs/clsx"
import type { ComponentProps, ReactElement, ReactNode } from "react"

export function Card({ className, ...rest }: ComponentProps<"div">): ReactElement {
	return <div {...rest} className={cn("rounded-lg border border-border bg-surface", className)} />
}

type CardHeaderProps = {
	title: string
	description?: string
	actions?: ReactNode
	className?: string
}

export function CardHeader({
	title,
	description,
	actions,
	className,
}: CardHeaderProps): ReactElement {
	return (
		<div
			className={cn(
				"flex items-center justify-between gap-4 px-5 pt-[18px] pb-3.5 max-[860px]:flex-wrap",
				className,
			)}
		>
			<div>
				<h3 className="text-[16px] leading-[22px]">{title}</h3>
				{description && <p className="mt-0.5 text-[13px] text-text-faint">{description}</p>}
			</div>
			{actions}
		</div>
	)
}

export function CardBody({ className, ...rest }: ComponentProps<"div">): ReactElement {
	return <div {...rest} className={cn("px-5 pt-1 pb-5", className)} />
}
