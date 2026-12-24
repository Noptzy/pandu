export const PANEL_FRAME = [
	"relative z-10 flex min-h-0 flex-col border-r border-border bg-surface",
	"max-[900px]:fixed max-[900px]:inset-x-0 max-[900px]:bottom-0 max-[900px]:z-[25] max-[900px]:h-[42dvh]",
	"max-[900px]:rounded-t-[20px] max-[900px]:border max-[900px]:shadow-lg",
	"max-[900px]:[transition:height_320ms_var(--ease-drawer)]",
]

export const MODE_GROUP = [
	"mx-auto max-[900px]:flex max-[900px]:*:flex-1",
	"max-[900px]:fixed max-[900px]:inset-x-3 max-[900px]:top-16 max-[900px]:z-[15]",
	"max-[900px]:overflow-x-auto max-[900px]:bg-surface max-[900px]:shadow-sm",
	"max-[900px]:[scrollbar-width:none] max-[900px]:*:px-2.5",
]

export const TOPBAR_FRAME =
	"relative z-20 col-span-full flex items-center gap-5 border-b border-border bg-surface pr-4 pl-5 max-[900px]:gap-2 max-[900px]:pr-2 max-[900px]:pl-3.5"

export const BRAND_LINK =
	"inline-flex items-center gap-2.5 text-accent no-underline dark:text-lilac-pale"

export const PRIMARY_NAV_LINK = [
	"ml-1.5 max-[900px]:h-[34px] max-[900px]:px-3 pointer-coarse:before:-inset-y-[5px]",
]
