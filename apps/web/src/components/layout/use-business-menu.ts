import { useNavigate } from "@tanstack/react-router"
import { businessInitials } from "./business-initials.ts"
import { SETTINGS_ITEM } from "./nav-items.ts"

export function useBusinessMenu(rawName: string | null) {
	const navigate = useNavigate()
	const name = rawName?.trim() ?? ""
	return {
		name,
		initials: businessInitials(name),
		triggerLabel: `Menu usaha ${name}`.trim(),
		settings: SETTINGS_ITEM,
		openSettings: () => {
			void navigate({ to: SETTINGS_ITEM.to })
		},
	}
}
