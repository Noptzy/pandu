import { describe, expect, it } from "vitest"
import { injectShell } from "../inject-shell.ts"

describe("injectShell", () => {
	it("mengisi elemen root dan membiarkan sisanya", () => {
		const html = '<body><div id="root"></div><script src="/a.js"></script></body>'

		expect(injectShell(html, "<p>Halo</p>")).toBe(
			'<body><div id="root"><p>Halo</p></div><script src="/a.js"></script></body>',
		)
	})

	it("mendahulukan gaya di atas skrip supaya kerangka tergambar lebih cepat", () => {
		const html =
			'<script src="/t.js"></script><script type="module" src="/a.js"></script><link rel="modulepreload" href="/b.js"><div id="root"></div>'

		expect(injectShell(html, "x")).toBe(
			'<script src="/t.js"></script><script type="module" fetchpriority="low" src="/a.js"></script><link rel="modulepreload" fetchpriority="low" href="/b.js"><div id="root">x</div>',
		)
	})

	it("memperlakukan tanda dolar sebagai teks biasa", () => {
		expect(injectShell('<div id="root"></div>', "Rp$& $1")).toBe('<div id="root">Rp$& $1</div>')
	})

	it("menggagalkan build bila elemen root tidak ada atau sudah berisi", () => {
		expect(() => injectShell("<div id='app'></div>", "x")).toThrow("root")
		expect(() => injectShell('<div id="root">lama</div>', "x")).toThrow("root")
	})
})
