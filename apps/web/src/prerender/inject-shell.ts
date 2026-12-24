const EMPTY_ROOT = '<div id="root"></div>'
const EARLY_SCRIPT = /<(script type="module"|link rel="modulepreload")/g

export function injectShell(html: string, markup: string): string {
	if (!html.includes(EMPTY_ROOT)) throw new Error("index.html tidak punya elemen root kosong")
	return html
		.replace(EARLY_SCRIPT, '<$1 fetchpriority="low"')
		.replace(EMPTY_ROOT, () => `<div id="root">${markup}</div>`)
}
