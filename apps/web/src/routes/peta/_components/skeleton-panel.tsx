import { Bone } from "@web/components/features/area/bone.tsx"
import { Icon } from "@web/components/ui/icon.tsx"
import { inputStyles } from "@web/components/ui/input.tsx"
import { groupStyles, itemStyles, SELECTED_PILL } from "@web/components/ui/segmented.tsx"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { PANEL_FRAME } from "../_constants/frames.ts"
import { LEFT_PANEL_TITLE } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { SKELETON_ROW_IDS } from "../_constants/skeleton.ts"

function RowBone(): ReactElement {
	return (
		<li className="grid grid-cols-[26px_minmax(0,1fr)_auto] items-center gap-3 px-3 py-2">
			<Bone className="size-6 rounded-leaf" />
			<span className="grid gap-1.5">
				<Bone className="h-3.5 w-3/5 rounded-[4px]" />
				<Bone className="h-3 w-2/5 rounded-[4px]" />
			</span>
			<Bone className="h-7 w-[38px] rounded-[2px_12px_2px_12px]" />
		</li>
	)
}

export function SkeletonPanel(): ReactElement {
	const tab = cn(itemStyles({ full: true }))

	return (
		<aside className={cn(PANEL_FRAME)}>
			<div aria-hidden="true" className="flex items-center gap-2 p-3">
				<div className={cn(groupStyles({ full: true }), "flex-1")}>
					<span data-selected="true" className={tab}>
						<span className={SELECTED_PILL} />
						<span className="relative">{LEFT_PANEL_TITLE}</span>
					</span>
					<span className={tab}>{PETA_COPY.assistantTab}</span>
				</div>
				<span className="hidden size-9 max-[900px]:block" />
			</div>
			<div className="px-3 pb-1">
				<div className="relative">
					<Icon
						name="search"
						className="pointer-events-none absolute top-[13px] left-3 text-text-faint pointer-coarse:top-3.5"
					/>
					<input
						readOnly
						tabIndex={-1}
						aria-label={PETA_COPY.searchLabel}
						placeholder={PETA_COPY.searchPlaceholder}
						className={inputStyles({ withIcon: true })}
					/>
				</div>
			</div>
			<ul className="m-0 grid min-h-0 list-none gap-0.5 overflow-hidden p-2">
				{SKELETON_ROW_IDS.map((id) => (
					<RowBone key={id} />
				))}
			</ul>
		</aside>
	)
}
