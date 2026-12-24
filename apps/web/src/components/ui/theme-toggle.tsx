import { cn } from "@web/libs/clsx"
import { useTheme } from "@web/libs/theme"
import type { ReactNode } from "react"
import { Button } from "react-aria-components"
import { iconButtonStyles } from "./icon-button.tsx"

function ToggleIcon({ children }: { children: ReactNode }) {
	return (
		<svg
			aria-hidden="true"
			viewBox="0 0 24 24"
			width="16"
			height="16"
			fill="none"
			stroke="currentColor"
			strokeWidth="1.6"
			strokeLinecap="round"
			strokeLinejoin="round"
			className="flex-none"
		>
			{children}
		</svg>
	)
}

export function ThemeToggle({ className }: { className?: string }) {
	const { dark, toggle } = useTheme()

	return (
		<Button
			aria-label={dark ? "Ganti ke mode terang" : "Ganti ke mode gelap"}
			onPress={toggle}
			className={cn(iconButtonStyles(), className)}
		>
			<ToggleIcon>
				{dark ? (
					<>
						<circle cx="12" cy="12" r="4" />
						<path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
					</>
				) : (
					<path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z" />
				)}
			</ToggleIcon>
		</Button>
	)
}
