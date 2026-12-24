import { ButtonLink } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { CTA_ROW, WRAP } from "./landing-classes.ts"

export function Closing(): ReactElement {
	return (
		<section aria-labelledby="ajakan-akhir" className={WRAP}>
			<div className="plum mt-[104px] flex items-center justify-between gap-12 rounded-[4px_72px_4px_72px] bg-background p-14 text-text max-[1000px]:flex-col max-[1000px]:items-start max-[1000px]:gap-7 max-[640px]:mt-[72px] max-[640px]:rounded-[4px_44px_4px_44px] max-[640px]:px-6 max-[640px]:py-8">
				<h2
					id="ajakan-akhir"
					className="max-w-[22ch] text-[clamp(26px,3vw,38px)] leading-[1.14] tracking-[-.028em]"
				>
					Punya tiga lokasi incaran? Bandingkan dulu sebelum tanda tangan sewa
				</h2>
				<div className={cn(CTA_ROW, "flex-none")}>
					<ButtonLink to="/peta" variant="primary" size="lg">
						Buka peta Bandung
					</ButtonLink>
					<ButtonLink to="/daftar" size="lg" className="bg-transparent">
						Daftar gratis
					</ButtonLink>
				</div>
			</div>
		</section>
	)
}
