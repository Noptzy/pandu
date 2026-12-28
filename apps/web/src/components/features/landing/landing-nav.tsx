import { Link } from "@tanstack/react-router"
import { Brand, ButtonLink, ThemeToggle } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { LIME_CTA, PILL } from "./landing-classes.ts"
import { LANDING_NAV_LINKS } from "./section-ids.ts"
import { useScrolled } from "./use-scrolled.ts"

const BAR = [
	"fixed inset-x-0 top-0 z-50 flex h-[68px] items-center gap-9 border-b border-transparent px-[max(32px,calc((100vw-1240px)/2+32px))]",
	"[transition:background-color_200ms_ease,border-color_200ms_ease] data-[scrolled=true]:border-border data-[scrolled=true]:bg-background",
	"max-[640px]:h-[60px] max-[640px]:gap-2 max-[640px]:pr-2 max-[640px]:pl-4",
]

export function LandingNav(): ReactElement {
	const scrolled = useScrolled()
	return (
		<header data-scrolled={scrolled} className={cn(BAR)}>
			<Link to="/" aria-label="PANDU, halaman depan" className="no-underline">
				<Brand />
			</Link>
			<nav aria-label="Utama" className="flex gap-7 max-[1000px]:hidden">
				{LANDING_NAV_LINKS.map((item) => (
					<Link
						key={item.hash}
						to="/"
						hash={item.hash}
						className="py-2 font-semibold text-text-muted no-underline [transition:color_160ms_ease] hover:text-text"
					>
						{item.label}
					</Link>
				))}
			</nav>
			<div className="ml-auto flex items-center gap-1.5">
				<ThemeToggle />
				<ButtonLink to="/masuk" variant="ghost" className={PILL}>
					Masuk
				</ButtonLink>
				<ButtonLink to="/peta" variant="primary" className={LIME_CTA}>
					Buka peta
				</ButtonLink>
			</div>
		</header>
	)
}
