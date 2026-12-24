import { describe, expect, it } from "vitest"
import { FIELD_MESSAGES } from "../field-messages.ts"

const SERVER_CODES = [
	"REQUEST_STILL_RUNNING",
	"IDEMPOTENCY_KEY_REUSED",
	"NAME_REQUIRED",
	"NAME_TOO_SHORT",
	"NAME_TOO_LONG",
	"NAME_INVALID",
	"EMAIL_REQUIRED",
	"EMAIL_TOO_LONG",
	"EMAIL_INVALID",
	"EMAIL_TAKEN",
	"PASSWORD_REQUIRED",
	"PASSWORD_TOO_SHORT",
	"PASSWORD_TOO_LONG",
	"BUSINESS_NAME_REQUIRED",
	"BUSINESS_NAME_TOO_SHORT",
	"BUSINESS_NAME_TOO_LONG",
	"BUSINESS_NAME_INVALID",
	"STAGE_UNKNOWN",
	"AREA_UNKNOWN",
	"AREA_REQUIRED",
	"AREA_NOT_ALLOWED",
	"FNB_TYPE_UNKNOWN",
	"CUSTOMER_UNKNOWN",
	"PRICE_RANGE_UNKNOWN",
	"CONFIRM_MISMATCH",
	"REQUIRED",
	"INVALID_ID",
	"ID_OUT_OF_RANGE",
	"UNKNOWN_PROFILE",
	"AREA_COUNT",
	"DUPLICATE_AREA",
	"INVALID_QUERY",
	"INVALID_PATH",
	"NAME_TAKEN",
	"MENU_FULL",
	"CATEGORY_UNKNOWN",
	"UNIT_UNKNOWN",
	"PRICE_INVALID",
	"COST_INVALID",
	"COST_ABOVE_PRICE",
	"STOCK_INVALID",
	"SHELF_LIFE_INVALID",
	"MENU_ITEM_REQUIRED",
	"MENU_ITEM_UNKNOWN",
	"DATE_INVALID",
	"DATE_IN_FUTURE",
	"DATE_TOO_OLD",
	"QUANTITY_INVALID",
	"REVENUE_INVALID",
	"FILE_EMPTY",
	"FILE_TOO_LARGE",
	"FILE_TOO_MANY_ROWS",
	"FILE_TYPE_UNSUPPORTED",
	"FILE_UNREADABLE",
	"COLUMNS_MISSING",
	"IMPORT_TOKEN_INVALID",
	"MENU_CHANGED",
	"ALREADY_DECIDED",
	"ACTION_UNAVAILABLE",
	"PLAN_EMPTY",
	"EMPTY_PLAN",
	"ZERO_QUANTITY",
	"NO_SALES_SELECTED",
	"NO_MENU",
	"NOTHING_TO_PRODUCE",
	"WEIGHT_TOTAL_INVALID",
	"WEIGHT_OUT_OF_RANGE",
]

describe("FIELD_MESSAGES", () => {
	it.each(SERVER_CODES)("has a friendly Indonesian text for %s", (code) => {
		const message = FIELD_MESSAGES.get(code)
		expect(message).toBeTruthy()
		expect(message).toMatch(/[.!]$|nama@domain\.id$/)
		expect(message).not.toMatch(/sql|select |stack|exception|\.rs\b/i)
	})

	it("holds no code that the server does not know", () => {
		expect([...FIELD_MESSAGES.keys()].sort()).toEqual([...SERVER_CODES].sort())
	})

	it("states the real password and name limits", () => {
		expect(FIELD_MESSAGES.get("PASSWORD_TOO_SHORT")).toContain("12")
		expect(FIELD_MESSAGES.get("PASSWORD_TOO_LONG")).toContain("128")
		expect(FIELD_MESSAGES.get("NAME_TOO_LONG")).toContain("80")
		expect(FIELD_MESSAGES.get("BUSINESS_NAME_TOO_LONG")).toContain("80")
	})

	it("returns nothing for an unknown or hostile code", () => {
		expect(FIELD_MESSAGES.get("__proto__")).toBeUndefined()
		expect(FIELD_MESSAGES.get("")).toBeUndefined()
	})
})
