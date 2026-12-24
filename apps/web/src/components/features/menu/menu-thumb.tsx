import { Icon, type IconName } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import { cva, type VariantProps } from "class-variance-authority"
import type { ReactElement } from "react"
import { menuPhoto } from "./menu-photo.ts"

const thumb = cva("flex-none overflow-hidden bg-surface-3 object-cover text-text-muted", {
	variants: {
		size: {
			md: "size-[42px] rounded-[3px_14px_3px_14px]",
			lg: "size-14 rounded-[3px_18px_3px_18px]",
		},
		isMuted: { true: "opacity-70 grayscale-[.7]", false: "" },
	},
	defaultVariants: { size: "md", isMuted: false },
})

type MenuThumbProps = VariantProps<typeof thumb> & {
	name: string
	icon: IconName
}

export function MenuThumb(props: MenuThumbProps): ReactElement {
	const photo = menuPhoto(props.name)
	const style = thumb({ size: props.size, isMuted: props.isMuted })
	return (
		<>
			{photo && <img src={photo} alt="" width={56} height={56} loading="lazy" className={style} />}
			{!photo && (
				<span aria-hidden="true" className={cn(style, "grid place-items-center")}>
					<Icon name={props.icon} />
				</span>
			)}
		</>
	)
}
