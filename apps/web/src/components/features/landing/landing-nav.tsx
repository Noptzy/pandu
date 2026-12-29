import { Link } from "@tanstack/react-router"
import { Brand, ButtonLink, ThemeToggle } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { LIME_CTA, PILL } from "./landing-classes.ts"
import { LANDING_NAV_LINKS } from "./section-ids.ts"
import { useScrolled } from "./use-scrolled.ts"

const BAR =
	"pointer-events-none fixed inset-x-0 top-0 z-50 grid grid-cols-[1fr_auto_1fr] items-center gap-3 px-[max(32px,calc((100vw-1240px)/2+32px))] pt-3 max-[640px]:pointer-events-auto max-[640px]:inset-x-2 max-[640px]:top-2 max-[640px]:flex max-[640px]:justify-between max-[640px]:gap-1 max-[640px]:rounded-full max-[640px]:bg-surface max-[640px]:shadow-sm max-[640px]:p-0 max-[640px]:data-[scrolled=true]:shadow-lg"

// Halaman yang tergulir dipudarkan di belakang navbar agar tidak bertabrakan dengan kapsulnya.
const BACKDROP =
	"pointer-events-none fixed inset-x-0 top-0 z-40 h-24 bg-linear-to-b from-background from-65% to-transparent opacity-0 backdrop-blur-md [mask-image:linear-gradient(to_bottom,black_70%,transparent)] [transition:opacity_200ms_ease] data-[scrolled=true]:opacity-100 max-[640px]:h-20"

const CAPSULE =
	"pointer-events-auto flex h-12 items-center rounded-full bg-surface shadow-sm [transition:box-shadow_200ms_ease] group-data-[scrolled=true]:shadow-lg max-[640px]:bg-transparent max-[640px]:shadow-none max-[640px]:group-data-[scrolled=true]:shadow-none"

const NAV_LINK =
	"flex h-10 items-center rounded-full px-4 font-semibold whitespace-nowrap text-text-muted no-underline [transition:background-color_160ms_ease,color_160ms_ease] hover:bg-surface-2 hover:text-text data-[status=active]:bg-text data-[status=active]:text-background"

export function LandingNav(): ReactElement {
	const scrolled = useScrolled()
	return (
		<>
			<div aria-hidden="true" data-scrolled={scrolled} className={BACKDROP} />
			<header data-scrolled={scrolled} className={cn("group", BAR)}>
				<Link
					to="/"
					aria-label="PANDU, halaman depan"
					className={cn(
						CAPSULE,
						"justify-self-start px-4 no-underline max-[640px]:px-3 max-[360px]:px-2",
					)}
				>
					<Brand />
				</Link>
				<nav aria-label="Utama" className={cn(CAPSULE, "gap-1 px-1 max-[1000px]:hidden")}>
					{LANDING_NAV_LINKS.map((item) => (
						<Link
							key={item.hash}
							to="/"
							hash={item.hash}
							activeOptions={{ includeHash: true }}
							className={NAV_LINK}
						>
							{item.label}
						</Link>
					))}
				</nav>
				<div className={cn(CAPSULE, "col-start-3 gap-1 justify-self-end px-1 max-[640px]:gap-0")}>
					<ThemeToggle />
					<ButtonLink
						to="/masuk"
						variant="ghost"
						className={cn(PILL, "max-[640px]:px-3 max-[360px]:px-2")}
					>
						Masuk
					</ButtonLink>
					<ButtonLink
						to="/peta"
						variant="primary"
						className={cn(LIME_CTA, "max-[640px]:px-3 max-[360px]:px-2")}
					>
						Buka peta
					</ButtonLink>
				</div>
			</header>
		</>
	)
}
