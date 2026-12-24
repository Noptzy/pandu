import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import { FOOTER_TAGLINE, MAP_CREDIT_SEGMENTS } from "./footer-credits.ts"
import { WRAP } from "./landing-classes.ts"

export function LandingFooter(): ReactElement {
	return (
		<footer
			className={cn(
				WRAP,
				"flex flex-wrap justify-between gap-x-10 gap-y-1.5 pt-8 pb-10 text-[13px] leading-5 text-text-faint",
			)}
		>
			<p>
				<b className="mr-1.5 font-bold text-text-muted">PANDU</b>
				{FOOTER_TAGLINE}
			</p>
			<p>
				{MAP_CREDIT_SEGMENTS.map((segment) => (
					<span key={segment.text}>
						{segment.href && (
							<a
								href={segment.href}
								className="underline decoration-border-strong underline-offset-2 hover:decoration-current"
							>
								{segment.text}
							</a>
						)}
						{!segment.href && segment.text}
					</span>
				))}
			</p>
		</footer>
	)
}
