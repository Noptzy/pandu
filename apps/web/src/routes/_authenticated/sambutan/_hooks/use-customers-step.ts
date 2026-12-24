import { useSelector } from "@tanstack/react-store"
import { CUSTOMER_OPTIONS, PRICE_OPTIONS } from "../_constants/welcome-options.ts"
import { ANSWER_FIELD } from "../_constants/welcome-values.ts"
import { answerErrorId } from "../_data/answer-error-id.ts"
import { parseCustomers, parsePriceRange } from "../_data/answer-parsers.ts"
import { chooseCustomers, choosePriceRange, welcomeStore } from "../_stores/welcome-store.ts"

export function useCustomersStep() {
	const customers = useSelector(welcomeStore, (state) => state.customers)
	const priceRange = useSelector(welcomeStore, (state) => state.priceRange)
	const customersError = useSelector(welcomeStore, (state) => state.errors.customers)
	const priceError = useSelector(welcomeStore, (state) => state.errors.priceRange)
	return {
		customerItems: CUSTOMER_OPTIONS,
		priceItems: PRICE_OPTIONS,
		customers,
		priceRange,
		customersError,
		priceError,
		customersErrorId: answerErrorId(ANSWER_FIELD.customers),
		priceErrorId: answerErrorId(ANSWER_FIELD.priceRange),
		customersDescribedBy: customersError ? answerErrorId(ANSWER_FIELD.customers) : undefined,
		priceDescribedBy: priceError ? answerErrorId(ANSWER_FIELD.priceRange) : undefined,
		customersInvalid: Boolean(customersError),
		priceInvalid: Boolean(priceError),
		onCustomers: (values: string[]) => chooseCustomers(parseCustomers(values)),
		onPrice: (value: string) => {
			const parsed = parsePriceRange(value)
			if (parsed) choosePriceRange(parsed)
		},
	}
}
