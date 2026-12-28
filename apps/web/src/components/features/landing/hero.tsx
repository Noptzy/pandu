import { AreaPicker } from "@web/components/features/area-shapes"
import { ButtonLink, Segmented } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { AskBox } from "./ask-box.tsx"
import { Highlights } from "./highlights.tsx"
import { CARD, CTA_ROW, LIME_CTA, PILL, WRAP } from "./landing-classes.ts"
import { RankCard } from "./rank-card.tsx"
import { ScoreStrip } from "./score-strip.tsx"
import { useHero } from "./use-hero.ts"

const CARDS =
	"mt-14 grid grid-cols-[minmax(0,.82fr)_minmax(0,1.2fr)_minmax(0,.98fr)] items-center gap-5 max-[1000px]:mx-auto max-[1000px]:max-w-[560px] max-[1000px]:grid-cols-1 max-[640px]:mt-10"

export function Hero(): ReactElement {
	const view = useHero()
	return (
		<section className={cn(WRAP, "pt-32 text-center max-[640px]:pt-[92px]")}>
			<h1 className="mx-auto max-w-[1000px] text-[clamp(38px,5.4vw,70px)] leading-[1.04] font-extrabold tracking-[-.045em]">
				Sebelum sewa tempat, cek dulu{" "}
				<mark className="rounded-[14px] bg-(--lime) box-decoration-clone px-2.5 text-(--lime-ink) max-[640px]:rounded-[10px] max-[640px]:px-1.5">
					peta F&amp;B
				</mark>{" "}
				Bandung
			</h1>
			<p className="mx-auto mt-6 mb-7 max-w-[56ch] text-[18px] leading-[29px] text-text-muted max-[640px]:mt-4 max-[640px]:text-[16px] max-[640px]:leading-[25px]">
				PANDU menilai 30 kecamatan untuk kedai kopi dan warung makan, dari 5.775 titik kafe,
				restoran, dan kedai camilan. Gratis, tanpa akun.
			</p>
			<div className="mx-auto max-w-[580px] text-left">
				<AskBox />
			</div>
			<div className={cn(CTA_ROW, "mt-4 justify-center")}>
				<ButtonLink to="/peta" variant="primary" size="lg" className={LIME_CTA}>
					Buka peta Bandung
				</ButtonLink>
				<ButtonLink to="/daftar" size="lg" className={PILL}>
					Daftar gratis
				</ButtonLink>
			</div>
			<div className={cn(CARDS, "text-left")}>
				<RankCard
					areas={view.top}
					value={view.areaId}
					onPick={view.pickArea}
					className="min-[1001px]:-rotate-2"
				/>
				<div className={cn(CARD, "relative z-[1] p-5 max-[640px]:p-3.5")}>
					<Segmented
						label="Skor untuk"
						items={view.profiles}
						value={view.mode}
						onChange={view.setProfile}
						full
						className="mb-3"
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
			</div>
			<Highlights />
		</section>
	)
}
