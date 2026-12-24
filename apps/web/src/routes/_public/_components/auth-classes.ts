export const SUBMIT_BUTTON_CLASS = "h-12 w-full rounded-[12px] text-[15px]"

export const FORM_GRID_CLASS = [
	"mt-7 grid gap-[18px]",
	"[&_input:not([type=checkbox])]:h-[46px] [&_input:not([type=checkbox])]:text-[15px] pointer-coarse:[&_input:not([type=checkbox])]:text-[16px]",
	"[&_input+button]:top-[5px] [&_input+button]:right-[5px]",
].join(" ")
