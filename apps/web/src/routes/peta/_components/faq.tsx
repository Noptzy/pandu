import { Accordion } from "@web/components/ui"
import type { ReactElement } from "react"
import type { FaqItem } from "../_constants/faq.ts"

type FaqProps = {
	items: readonly FaqItem[]
}

export function Faq(props: FaqProps): ReactElement {
	return (
		<section className="grid min-w-0 gap-3">
			<h3 className="text-[15px]">Pertanyaan yang sering muncul</h3>
			<Accordion items={props.items} headingLevel={4} />
		</section>
	)
}
