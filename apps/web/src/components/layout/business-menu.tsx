import { Icon, Menu, MenuDivider, MenuItem } from "@web/components/ui"
import type { ReactElement } from "react"
import { useBusinessMenu } from "./use-business-menu.ts"

type BusinessMenuProps = {
	name: string | null
	district: string | null
	isLoggingOut: boolean
	onLogout: () => void
}

function BusinessName(props: { name: string; district: string | null }): ReactElement {
	return (
		<span className="min-w-0 flex-1 max-[860px]:hidden">
			<b className="block truncate text-[14px] leading-[18px] font-semibold">{props.name}</b>
			{props.district && (
				<span className="block truncate text-[12px] leading-4 text-text-faint">
					{props.district}
				</span>
			)}
		</span>
	)
}

function NameSkeleton(): ReactElement {
	return (
		<span data-skeleton="" className="grid flex-1 gap-1.5 max-[860px]:hidden">
			<span className="h-3 w-24 rounded-[4px] bg-surface-3" />
			<span className="h-2.5 w-14 rounded-[4px] bg-surface-3" />
		</span>
	)
}

export function BusinessMenu(props: BusinessMenuProps): ReactElement {
	const view = useBusinessMenu(props.name)
	return (
		<Menu
			label="Menu usaha"
			placement="top start"
			triggerLabel={view.triggerLabel}
			triggerClassName="flex h-12 w-full min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-full border-0 bg-transparent pr-3 pl-1.5 text-left [transition:background-color_160ms_ease] hover:bg-surface max-[860px]:w-auto max-[860px]:flex-none max-[860px]:px-1.5"
			trigger={
				<>
					<span
						aria-hidden="true"
						className="grid size-8 flex-none place-items-center rounded-full bg-(--lime) text-[12px] font-bold text-(--lime-ink)"
					>
						{view.initials}
					</span>
					{view.name && <BusinessName name={view.name} district={props.district} />}
					{!view.name && <NameSkeleton />}
					<Icon name="down" className="rotate-180 text-text-faint max-[860px]:hidden" />
				</>
			}
		>
			<MenuItem
				icon={view.settings.icon}
				label={view.settings.label}
				onSelect={view.openSettings}
			/>
			<MenuDivider />
			<MenuItem
				icon="logout"
				label="Keluar"
				isDisabled={props.isLoggingOut}
				onSelect={props.onLogout}
			/>
		</Menu>
	)
}
