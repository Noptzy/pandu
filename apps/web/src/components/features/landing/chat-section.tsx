import { SuggestionList } from "@web/components/features/assistant/suggestion-list.tsx"
import { SectionBoundary } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import { lazy, type ReactElement } from "react"
import { SECTION, SECTION_TEXT, SECTION_TITLE, WRAP } from "./landing-classes.ts"
import { landingActions } from "./landing-store.ts"

const LandingChat = lazy(() => import("./landing-chat.tsx"))

const EXAMPLES = [
	"Cari 3 area warung makan dengan pesaing paling sedikit",
	"Kenapa Kiaracondong skornya paling tinggi?",
] as const

export function ChatSection(): ReactElement {
	return (
		<section
			aria-labelledby="tanya-asisten"
			className={cn(
				WRAP,
				SECTION,
				"grid grid-cols-[minmax(0,.8fr)_minmax(0,1.2fr)] items-center gap-[72px] max-[1000px]:grid-cols-1 max-[1000px]:gap-9",
			)}
		>
			<div>
				<h2 id="tanya-asisten" className={SECTION_TITLE}>
					Bingung pilih yang mana? Tanya saja
				</h2>
				<p className={SECTION_TEXT}>
					Tulis saja seperti chat ke teman. Asisten membandingkan kecamatannya, bilang apa yang
					bagus dan apa yang perlu kamu waspadai. Tidak ada yang disimpan sebelum kamu setuju.
				</p>
				<SuggestionList questions={EXAMPLES} onPick={landingActions.ask} className="mt-6" />
			</div>
			<div className="h-[668px] overflow-hidden rounded-[28px] bg-surface shadow-lg max-[640px]:h-[820px] [&_.border-accent-line]:border-transparent">
				<SectionBoundary name="landing-chat" failedText="Asisten belum bisa dimuat." pending={null}>
					<LandingChat />
				</SectionBoundary>
			</div>
		</section>
	)
}
