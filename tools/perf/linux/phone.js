// phone.js <invite> <seconds> <shot>: a phone's browser pairs with the panel, stays that long and is closed.
const { chromium, devices } = require('playwright');
(async () => {
  const [invite, seconds, shot] = process.argv.slice(2);
  const browser = await chromium.launch();
  const page = await (await browser.newContext({ ...devices['Pixel 7'] })).newPage();
  const faults = [];
  page.on('pageerror', e => faults.push('' + e)); page.on('console', m => m.type() === 'error' && faults.push(m.text()));
  await page.goto(invite); await page.waitForTimeout(2500);
  for (const label of ['Continue', 'Got it', 'Mods']) { const b = page.getByRole('button', { name: label, exact: false }).first(); if (await b.isVisible().catch(() => false)) await b.click().catch(() => {}); }
  await page.waitForTimeout(1000);
  await page.screenshot({ path: shot });
  console.log('phone: ' + (await page.title()) + ' ' + page.url() + ' faults ' + JSON.stringify(faults.slice(0, 4)));
  await page.waitForTimeout(seconds * 1000);
  await browser.close();
})().catch(e => { console.log('phone failed: ' + e); process.exit(1); });
