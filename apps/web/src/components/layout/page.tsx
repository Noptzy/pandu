import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"

type PageProps = {
	className?: string
	children: ReactNode
}

type PageHeadProps = {
	title: string
	subtitle?: string
	actions?: ReactNode
}

export function Page(props: PageProps): ReactElement {
	return (
		<div
			className={cn(
				"w-full max-w-[1360px] px-8 pt-7 pb-10 max-[860px]:px-4 max-[860px]:pt-5 max-[860px]:pb-7",
				props.className,
			)}
		>
			{props.children}
		</div>
	)
}

export function PageHead(props: PageHeadProps): ReactElement {
	return (
		<div className="mb-6 flex items-center justify-between gap-4 max-[860px]:flex-wrap">
			<div>
				<h2 className="text-[32px] leading-10 font-extrabold tracking-[-.035em] max-[860px]:text-[26px] max-[860px]:leading-8">
					{props.title}
				</h2>
				{props.subtitle && <p className="mt-1 text-[15px] text-text-muted">{props.subtitle}</p>}
			</div>
			{props.actions && <div className="flex flex-wrap gap-2">{props.actions}</div>}
		</div>
	)
}
