import { ChoiceCheckboxGroup, ChoiceGroup } from "@web/components/ui"
import type { ReactElement } from "react"
import { CUSTOMER_COPY, WELCOME_STEPS } from "../_constants/welcome-copy.ts"
import { useCustomersStep } from "../_hooks/use-customers-step.ts"
import { AnswerError } from "./answer-error.tsx"
import { StepHeading } from "./step-heading.tsx"

const CUSTOMERS_STEP = WELCOME_STEPS[2]
const CUSTOMERS_LABEL_ID = "l-pelanggan"
const PRICE_LABEL_ID = "l-harga"

export function CustomersStep(): ReactElement {
	const view = useCustomersStep()
	return (
		<>
			<StepHeading step={CUSTOMERS_STEP} />
			<div className="mt-6">
				<p id={CUSTOMERS_LABEL_ID} className="font-semibold">
					{CUSTOMER_COPY.customersLabel}
				</p>
				<p className="text-[13px] leading-[19px] text-text-muted">{CUSTOMER_COPY.customersHint}</p>
				<ChoiceCheckboxGroup
					name="customers"
					label={CUSTOMER_COPY.customersLabel}
					labelledBy={CUSTOMERS_LABEL_ID}
					describedBy={view.customersDescribedBy}
					isInvalid={view.customersInvalid}
					items={view.customerItems}
					value={view.customers}
					onChange={view.onCustomers}
					className="mt-2.5"
				/>
				<AnswerError id={view.customersErrorId} message={view.customersError} className="mt-2" />
			</div>
			<div className="mt-6">
				<p id={PRICE_LABEL_ID} className="font-semibold">
					{CUSTOMER_COPY.priceLabel}
				</p>
				<ChoiceGroup
					name="priceRange"
					label={CUSTOMER_COPY.priceLabel}
					labelledBy={PRICE_LABEL_ID}
					describedBy={view.priceDescribedBy}
					isInvalid={view.priceInvalid}
					variant="tier"
					items={view.priceItems}
					value={view.priceRange}
					onChange={view.onPrice}
					className="mt-2.5"
				/>
				<AnswerError id={view.priceErrorId} message={view.priceError} className="mt-2" />
			</div>
		</>
	)
}
