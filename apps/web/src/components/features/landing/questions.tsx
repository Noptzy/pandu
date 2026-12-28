import { Accordion } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { DATA_SOURCES, FAQ_ITEMS } from "./faq-items.ts"
import { CARD, SECTION, WRAP } from "./landing-classes.ts"
import { SECTION_IDS } from "./section-ids.ts"

const TITLE = "mb-3.5 text-[28px] leading-9 font-extrabold tracking-[-.03em]"

export function Questions(): ReactElement {
	return (
		<section
			id={SECTION_IDS.data}
			aria-label="Data dan pertanyaan"
			className={cn(
				WRAP,
				SECTION,
				"grid grid-cols-[minmax(0,1.1fr)_minmax(0,.9fr)] items-start gap-16 max-[1000px]:grid-cols-1 max-[1000px]:gap-9",
			)}
		>
			<div className={cn(CARD, "p-7 max-[640px]:p-5")}>
				<h2 className={TITLE}>Pertanyaan yang sering muncul</h2>
				<Accordion items={FAQ_ITEMS} headingLevel={3} size="lg" openId="akun" />
			</div>
			<div className={cn(CARD, "p-7 max-[640px]:p-5")}>
				<h2 className={TITLE}>Dari mana datanya</h2>
				<dl className="m-0">
					{DATA_SOURCES.map((source) => (
						<div key={source.id} className="border-b border-border py-[17px]">
							<dt className="text-[16px] font-semibold">{source.name}</dt>
							<dd className="m-0 mt-0.5 text-[15px] leading-[23px] text-text-muted">
								{source.text}
							</dd>
						</div>
					))}
				</dl>
			</div>
		</section>
	)
}
