import { AreaPicker } from "@web/components/features/area-shapes"
import { ButtonLink, Segmented } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { AskBox } from "./ask-box.tsx"
import { CTA_ROW, WRAP } from "./landing-classes.ts"
import { ScoreStrip } from "./score-strip.tsx"
import { useHero } from "./use-hero.ts"

const HERO =
	"grid grid-cols-[minmax(0,1fr)_minmax(0,1.12fr)] items-center gap-x-14 gap-y-7 pt-24 max-[1000px]:grid-cols-1 max-[1000px]:gap-9 max-[640px]:gap-6 max-[640px]:pt-[84px]"

export function Hero(): ReactElement {
	const view = useHero()
	return (
		<section className={cn(WRAP, HERO)}>
			<div>
				<h1 className="text-[clamp(36px,4.5vw,60px)] leading-[1.05] font-bold tracking-[-.036em] text-accent dark:text-lilac-pale">
					Sebelum sewa tempat, cek dulu peta F&amp;B Bandung
				</h1>
				<p className="mt-[18px] mb-6 max-w-[50ch] text-[17px] leading-[27px] text-text-muted max-[640px]:mt-4 max-[640px]:mb-[22px] max-[640px]:text-[16px] max-[640px]:leading-[25px]">
					PANDU menilai 30 kecamatan untuk kedai kopi dan warung makan, dari 5.775 titik kafe,
					restoran, dan kedai camilan. Gratis, tanpa akun.
				</p>
				<AskBox />
				<div className={cn(CTA_ROW, "mt-4")}>
					<ButtonLink to="/peta" variant="primary" size="lg">
						Buka peta Bandung
					</ButtonLink>
					<ButtonLink to="/daftar" size="lg">
						Daftar gratis
					</ButtonLink>
				</div>
			</div>
			<div className="relative max-[1000px]:max-w-[640px]">
				<Segmented
					label="Skor untuk"
					items={view.profiles}
					value={view.mode}
					onChange={view.setProfile}
					className="absolute top-0 right-0 z-[1] max-[640px]:static max-[640px]:mb-3.5 max-[640px]:flex max-[640px]:*:flex-1"
				/>
				<AreaPicker
					label="Peta skor 30 kecamatan Kota Bandung, pilih kecamatan untuk melihat skornya"
					mode={view.mode}
					ranks={3}
					value={view.areaId}
					onPick={view.pickArea}
				/>
			</div>
			<ScoreStrip view={view.strip} />
		</section>
	)
}
