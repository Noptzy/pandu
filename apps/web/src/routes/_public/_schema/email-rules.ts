export const EMAIL_MAX_LENGTH = 254

const LOCAL_MAX_LENGTH = 64
const LABEL_MAX_LENGTH = 63
const TOP_LEVEL_MIN_LENGTH = 2
const LOCAL_PART = /^[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+$/
const DOMAIN_LABEL = /^[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?$/
const ONLY_DIGITS = /^\d+$/

export function codePointLength(value: string): number {
	return Array.from(value).length
}

function isLocalPartValid(local: string): boolean {
	return (
		local.length <= LOCAL_MAX_LENGTH &&
		LOCAL_PART.test(local) &&
		!local.startsWith(".") &&
		!local.endsWith(".") &&
		!local.includes("..")
	)
}

function isDomainValid(domain: string): boolean {
	const labels = domain.split(".")
	const topLevel = labels.at(-1) ?? ""
	return (
		labels.length >= 2 &&
		labels.every((label) => label.length <= LABEL_MAX_LENGTH && DOMAIN_LABEL.test(label)) &&
		topLevel.length >= TOP_LEVEL_MIN_LENGTH &&
		!ONLY_DIGITS.test(topLevel)
	)
}

export function isEmailFormatValid(trimmed: string): boolean {
	const separator = trimmed.indexOf("@")
	if (separator === -1) return false
	return (
		isLocalPartValid(trimmed.slice(0, separator)) && isDomainValid(trimmed.slice(separator + 1))
	)
}
