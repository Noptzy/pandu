import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"

type BrandProps = {
	width?: number
	className?: string
}

const RATIO = 0.75

export function Brand({ width = 28, className }: BrandProps): ReactElement {
	const height = width * RATIO
	return (
		<span
			className={cn(
				"inline-flex items-center gap-2.5 text-accent dark:text-lilac-pale plum:text-lilac-pale",
				className,
			)}
		>
			<img
				className="dark:hidden plum:hidden"
				src="/logo-mark.png"
				alt=""
				width={width}
				height={height}
			/>
			<img
				className="hidden dark:block plum:block"
				src="/logo-mark-gelap.png"
				alt=""
				width={width}
				height={height}
			/>
			<b className="text-[16px] font-bold tracking-[.08em]">PANDU</b>
		</span>
	)
}
