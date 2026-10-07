const { chromium } = require('playwright');
(async () => {
  const [,, html, out, w, scheme] = process.argv;
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: parseInt(w||'1200'), height: 800 }, colorScheme: scheme||'light', deviceScaleFactor: 1 });
  await p.goto('file://' + html);
  await p.screenshot({ path: out, fullPage: true });
  await b.close();
})();
