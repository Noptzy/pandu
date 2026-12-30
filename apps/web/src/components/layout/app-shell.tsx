import { Link } from "@tanstack/react-router"
import { Brand, ThemeToggle } from "@web/components/ui"
import type { ReactElement, ReactNode } from "react"
import { BusinessMenu } from "./business-menu.tsx"
import { SideNav } from "./side-nav.tsx"
import { useAppShell } from "./use-app-shell.ts"

export type AppShellProps = {
	businessName: string | null
	district: string | null
	pendingApprovals: number
	onLogout: () => void
	isLoggingOut?: boolean
	children: ReactNode
}

export function AppShell(props: AppShellProps): ReactElement {
	const shell = useAppShell()
	return (
		<div
			data-dashboard=""
			className="min-[861px]:grid min-[861px]:min-h-dvh min-[861px]:grid-cols-[236px_minmax(0,1fr)] min-[861px]:before:fixed min-[861px]:before:inset-y-0 min-[861px]:before:left-0 min-[861px]:before:w-[236px] min-[861px]:before:bg-surface-2 max-[860px]:pb-16"
		>
			<header className="sticky top-0 z-[32] flex min-[861px]:pointer-events-none min-[861px]:h-dvh min-[861px]:flex-col min-[861px]:border-r min-[861px]:border-border min-[861px]:px-3 min-[861px]:py-4 min-[861px]:*:pointer-events-auto max-[860px]:z-30 max-[860px]:h-14 max-[860px]:items-center max-[860px]:border-b max-[860px]:border-border max-[860px]:bg-background max-[860px]:pr-2 max-[860px]:pl-4">
				<Link
					to="/"
					aria-label="PANDU, ke halaman depan"
					className="flex h-10 items-center no-underline min-[861px]:mb-4 min-[861px]:px-2.5"
				>
					<Brand />
				</Link>
				<SideNav
					items={shell.items}
					activeKey={shell.activeKey}
					pendingApprovals={props.pendingApprovals}
				/>
				<div className="mt-auto flex items-center gap-0.5 max-[860px]:mt-0 max-[860px]:ml-auto max-[860px]:flex-row-reverse max-[860px]:gap-1.5">
					<BusinessMenu
						name={props.businessName}
						district={props.district}
						isLoggingOut={props.isLoggingOut ?? false}
						onLogout={props.onLogout}
					/>
					<ThemeToggle />
				</div>
			</header>
			<main className="min-h-0 min-w-0">
				{shell.title && <h1 className="sr-only">{shell.title}</h1>}
				{props.children}
			</main>
		</div>
	)
}
