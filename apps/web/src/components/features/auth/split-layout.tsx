import { Link } from "@tanstack/react-router"
import { Brand, ThemeToggle } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"

type SplitLayoutProps = {
	brandLinked?: boolean
	wide?: boolean
	aside: ReactNode
	children: ReactNode
}

const STAGE = [
	"mx-auto grid w-[min(400px,100%)] flex-1 content-center pt-6 pb-12",
	"max-[1024px]:order-3 max-[1024px]:w-full max-[1024px]:max-w-[540px] max-[1024px]:flex-none max-[1024px]:px-5 max-[1024px]:pt-8 max-[1024px]:pb-10",
]

export function SplitLayout(props: SplitLayoutProps): ReactElement {
	return (
		<div className="grid min-h-dvh grid-cols-[minmax(480px,1fr)_minmax(0,1.12fr)] max-[1024px]:flex max-[1024px]:flex-col">
			<div className="flex min-w-0 flex-col px-10 pb-10 max-[1024px]:contents">
				<header className="flex h-[72px] flex-none items-center justify-between max-[1024px]:order-1 max-[1024px]:h-[60px] max-[1024px]:pr-2 max-[1024px]:pl-5">
					{props.brandLinked && (
						<Link to="/" aria-label="PANDU, ke halaman depan" className="no-underline">
							<Brand />
						</Link>
					)}
					{!props.brandLinked && <Brand />}
					<ThemeToggle />
				</header>
				<main className={cn(STAGE, props.wide && "w-[min(500px,100%)]")}>{props.children}</main>
			</div>
			{props.aside}
		</div>
	)
}
