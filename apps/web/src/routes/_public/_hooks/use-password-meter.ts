import { useFieldContext } from "@web/components/ui/form"
import { passwordLevel, passwordWords } from "../_data/password-strength.ts"

const BARS = [1, 2, 3] as const

export function usePasswordMeter() {
	const password = useFieldContext<string>().state.value
	const level = passwordLevel(password)
	return {
		level,
		words: passwordWords(password),
		bars: BARS.map((bar) => ({ id: bar, tone: bar <= level ? level : 0 }) as const),
	}
}
