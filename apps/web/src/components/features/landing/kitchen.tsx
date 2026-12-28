import { ButtonLink } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { KITCHEN_ROWS } from "./kitchen-rows.ts"
import { CARD, LIME_CTA, SECTION, SECTION_TEXT, SECTION_TITLE, WRAP } from "./landing-classes.ts"
import { SECTION_IDS } from "./section-ids.ts"

const HEAD =
	"border-b border-border pb-2.5 pl-4 text-right text-[13px] font-semibold text-text-faint first:pl-0 first:text-left max-[640px]:pl-2 max-[640px]:text-[12px]"

const CELL =
	"border-b border-border py-[17px] pl-4 text-right whitespace-nowrap text-text-muted max-[640px]:pl-2"

const NAME = "border-b border-border py-[17px] text-left font-semibold whitespace-nowrap"

const PLAN = "text-[20px] font-extrabold tracking-[-.01em] text-text max-[640px]:text-[15px]"

const SKIPPED = "text-[16px] font-medium tracking-normal text-text-faint max-[640px]:text-[14px]"

export function Kitchen(): ReactElement {
	return (
		<section
			id={SECTION_IDS.kitchen}
			aria-labelledby="produksi-judul"
			className={cn(
				WRAP,
				SECTION,
				"grid grid-cols-[minmax(0,1.2fr)_minmax(0,.8fr)] items-center gap-[72px] max-[1000px]:grid-cols-1 max-[1000px]:gap-9",
			)}
		>
			<div className="min-[1001px]:order-1">
				<h2 id="produksi-judul" className={SECTION_TITLE}>
					Sudah buka? Tahu besok harus masak berapa
				</h2>
				<p className={SECTION_TEXT}>
					Impor catatan penjualanmu. PANDU menghitung menu mana yang perlu dibuat besok dan berapa
					porsinya, supaya tidak kehabisan dan tidak terbuang.
				</p>
				<ButtonLink to="/daftar" size="lg" className={cn("mt-6", LIME_CTA)}>
					Coba dengan menumu
				</ButtonLink>
			</div>
			<div className={cn(CARD, "p-7 max-[640px]:p-4")}>
				<table className="w-full border-collapse text-[16px] max-[640px]:text-[14px]">
					<caption className="caption-bottom pt-3 text-left text-[13px] text-text-faint">
						Contoh dari usaha rekaan, Kopi Senja
					</caption>
					<thead>
						<tr>
							<th scope="col" className={HEAD}>
								Menu
							</th>
							<th scope="col" className={HEAD}>
								Laku per hari
							</th>
							<th scope="col" className={HEAD}>
								Sisa stok
							</th>
							<th scope="col" className={HEAD}>
								Buat besok
							</th>
						</tr>
					</thead>
					<tbody>
						{KITCHEN_ROWS.map((row) => (
							<tr key={row.name}>
								<th scope="row" className={cn(NAME, !row.isMade && "font-medium text-text-faint")}>
									<img
										src={row.photo}
										alt=""
										width={40}
										height={40}
										loading="lazy"
										className="mr-3 inline-block size-10 rounded-full object-cover align-middle max-[640px]:hidden"
									/>
									{row.name}
								</th>
								<td className={cn(CELL, !row.isMade && "text-text-faint")}>{row.daily}</td>
								<td className={cn(CELL, !row.isMade && "text-text-faint")}>{row.stock}</td>
								<td className={cn(CELL, PLAN, !row.isMade && SKIPPED)}>{row.plan}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</section>
	)
}
