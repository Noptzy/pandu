import { Link } from "@tanstack/react-router"
import { Icon } from "@web/components/ui"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import { approvalBadge } from "./approval-count.ts"
import type { NavItem, NavKey } from "./nav-items.ts"

type SideNavProps = {
	items: readonly NavItem[]
	activeKey: NavKey | null
	pendingApprovals: number
}

const itemStyles = cva(
	[
		"flex h-10 items-center gap-3 rounded-full px-3.5 text-[15px] font-semibold whitespace-nowrap no-underline [transition:background-color_160ms_ease,color_160ms_ease]",
		"max-[860px]:relative max-[860px]:h-[52px] max-[860px]:flex-col max-[860px]:justify-center max-[860px]:gap-0.5 max-[860px]:rounded-[18px] max-[860px]:px-1 max-[860px]:text-[12px] max-[860px]:leading-4",
	],
	{
		variants: {
			active: {
				true: "bg-text text-background",
				false: "text-text-muted hover:bg-surface hover:text-text",
			},
		},
	},
)

const badgeStyles = cva(
	[
		"ml-auto inline-grid h-5 min-w-5 place-items-center rounded-full px-1.5 text-[12px] font-bold not-italic",
		"max-[860px]:absolute max-[860px]:top-[3px] max-[860px]:left-[calc(50%+6px)] max-[860px]:ml-0 max-[860px]:h-[18px] max-[860px]:min-w-[18px] max-[860px]:px-[5px] max-[860px]:text-[11px]",
	],
	{
		variants: {
			active: {
				true: "bg-(--lime) text-(--lime-ink)",
				false: "bg-text text-background",
			},
		},
	},
)

function NavLink(props: { item: NavItem; active: boolean; badge: string | null }): ReactElement {
	return (
		<Link
			to={props.item.to}
			aria-current={(props.active && "page") || undefined}
			className={itemStyles({ active: props.active })}
		>
			<Icon name={props.item.icon} size={20} />
			{props.item.label}
			{props.badge && (
				<>
					<em aria-hidden="true" className={badgeStyles({ active: props.active })}>
						{props.badge}
					</em>
					<span className="sr-only">{`, ${props.badge} menunggu izin`}</span>
				</>
			)}
		</Link>
	)
}

export function SideNav(props: SideNavProps): ReactElement {
	const badge = approvalBadge(props.pendingApprovals)
	return (
		<nav
			aria-label="Menu dashboard"
			className="grid gap-0.5 max-[860px]:fixed max-[860px]:inset-x-0 max-[860px]:bottom-0 max-[860px]:z-45 max-[860px]:h-16 max-[860px]:grid-cols-4 max-[860px]:gap-1 max-[860px]:border-t max-[860px]:border-border max-[860px]:bg-surface max-[860px]:px-2 max-[860px]:py-1.5"
		>
			{props.items.map((item) => (
				<NavLink
					key={item.key}
					item={item}
					active={item.key === props.activeKey}
					badge={(item.showsApprovals && badge) || null}
				/>
			))}
		</nav>
	)
}
