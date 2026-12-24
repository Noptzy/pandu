import { type ReactElement, type ReactNode, useId } from "react"

type CardSectionProps = {
	title: string
	children: ReactNode
}

export function CardSection(props: CardSectionProps): ReactElement {
	const headingId = useId()

	return (
		<section aria-labelledby={headingId} className="px-5 py-4">
			<h3 id={headingId} className="mb-3 text-[14px]">
				{props.title}
			</h3>
			{props.children}
		</section>
	)
}
