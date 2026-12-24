import { buttonStyles } from "@web/components/ui/button.tsx"
import { groupStyles, itemStyles } from "@web/components/ui/segmented.tsx"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { BRAND_LINK, MODE_GROUP, PRIMARY_NAV_LINK, TOPBAR_FRAME } from "../_constants/frames.ts"
import { MODE_ITEMS } from "../_constants/modes.ts"
import { PETA_COPY } from "../_constants/peta-copy.ts"
import { BrandMark } from "./brand-mark.tsx"

export function SkeletonTopbar(): ReactElement {
	return (
		<header className={TOPBAR_FRAME}>
			<a href="/" aria-label="PANDU, kembali ke beranda" className={BRAND_LINK}>
				<BrandMark />
			</a>
			<h1 className="sr-only">{PETA_COPY.title}</h1>
			<div aria-hidden="true" className={cn(groupStyles(), MODE_GROUP)}>
				{MODE_ITEMS.map((item) => (
					<span key={item.id} className={itemStyles()}>
						{item.label}
					</span>
				))}
			</div>
			<nav aria-label="Akun" className="ml-auto flex items-center gap-1 min-[901px]:ml-0">
				<span
					aria-hidden="true"
					className={cn(buttonStyles({ variant: "ghost" }), "invisible max-[900px]:hidden")}
				>
					Cara menilai
				</span>
				<span aria-hidden="true" className="size-9 flex-none" />
				<a href="/masuk" className={cn(buttonStyles({ variant: "ghost" }), "max-[900px]:hidden")}>
					Masuk
				</a>
				<a href="/daftar" className={cn(buttonStyles({ variant: "primary" }), PRIMARY_NAV_LINK)}>
					Daftar gratis
				</a>
			</nav>
		</header>
	)
}
