import type { ReactElement } from "react"

export function BrandMark(): ReactElement {
	return (
		<>
			<img
				className="h-[19px] w-[26px] dark:hidden"
				src="/logo-mark.png"
				alt=""
				width="26"
				height="19"
			/>
			<img
				className="hidden h-[19px] w-[26px] dark:block"
				src="/logo-mark-gelap.png"
				alt=""
				width="26"
				height="19"
			/>
			<b className="text-[17px] font-bold tracking-[.06em] max-[900px]:text-[15px]">PANDU</b>
		</>
	)
}
