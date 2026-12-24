import { Link } from "@tanstack/react-router"
import { Button, ButtonLink, Segmented, ThemeToggle } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { BRAND_LINK, MODE_GROUP, PRIMARY_NAV_LINK, TOPBAR_FRAME } from "../_constants/frames.ts"
import { useTopbar } from "../_hooks/use-topbar.ts"
import { BrandMark } from "./brand-mark.tsx"

export function Topbar(): ReactElement {
	const view = useTopbar()

	return (
		<header className={TOPBAR_FRAME}>
			<Link to="/" aria-label="PANDU, kembali ke beranda" className={BRAND_LINK}>
				<BrandMark />
			</Link>
			<h1 className="sr-only">{view.title}</h1>
			<Segmented
				label="Warnai kecamatan berdasarkan"
				items={view.modeItems}
				value={view.mode}
				onChange={view.setMode}
				className={cn(MODE_GROUP)}
			/>
			<nav
				aria-label="Akun dan bantuan"
				className="ml-auto flex items-center gap-1 min-[901px]:ml-0"
			>
				<Button variant="ghost" onPress={view.openMethod} className="max-[900px]:hidden">
					Cara menilai
				</Button>
				<ThemeToggle />
				<ButtonLink variant="ghost" to="/masuk" className="max-[900px]:hidden">
					Masuk
				</ButtonLink>
				<ButtonLink variant="primary" to="/daftar" className={cn(PRIMARY_NAV_LINK)}>
					Daftar gratis
				</ButtonLink>
			</nav>
		</header>
	)
}
