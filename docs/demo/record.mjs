#!/usr/bin/env node
/**
 * Record the README demo videos against a running Escape Agent server.
 *
 * Prerequisites:
 *   - server on ESCAPE_BASE_URL (default http://127.0.0.1:4096)
 *   - a connected provider and a default model
 *   - Playwright Chromium (`npx playwright install chromium`)
 *
 * Usage:
 *   node docs/demo/record.mjs
 *   node docs/demo/record.mjs 03-subagent-explore
 *
 * The script never reads or writes API keys. Connect the provider through
 * FIREWORKS_API_KEY or Settings → Providers before recording.
 */
import { chromium } from "playwright"
import { mkdirSync, readdirSync, renameSync, rmSync } from "node:fs"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const BASE = process.env.ESCAPE_BASE_URL ?? "http://127.0.0.1:4096"
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "raw")
const only = process.argv[2]

mkdirSync(ROOT, { recursive: true })

const browser = await chromium.launch({
  headless: true,
  args: ["--no-sandbox", "--disable-dev-shm-usage"],
})

async function record(name, run) {
  const dir = join(ROOT, name)
  rmSync(dir, { recursive: true, force: true })
  mkdirSync(dir, { recursive: true })
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    colorScheme: "dark",
    locale: "en-US",
    recordVideo: { dir, size: { width: 1440, height: 900 } },
  })
  const page = await context.newPage()
  page.setDefaultTimeout(30000)
  try {
    await run(page)
    await page.waitForTimeout(800)
  } finally {
    await context.close()
  }
  const webm = readdirSync(dir).find((file) => file.endsWith(".webm"))
  if (!webm) throw new Error(`no video for ${name}`)
  renameSync(join(dir, webm), join(ROOT, `${name}.webm`))
  console.log("recorded", name)
}

async function openHome(page) {
  await page.goto(BASE + "/", { waitUntil: "domcontentloaded" })
  await page.locator(".ea-home-hero").waitFor({ timeout: 30000 })
  await page.getByRole("button", { name: "Settings" }).waitFor({ timeout: 30000 })
}

async function openNewSession(page) {
  await page.getByRole("button", { name: "New session", exact: true }).first().click()
  await page.locator('[data-component="new-session"]').waitFor()
  await page.locator('[data-component="composer-editor"]').first().waitFor()
}

async function typeAndSend(page, text) {
  const editor = page.locator('[data-component="composer-editor"]').first()
  await editor.click()
  await page.keyboard.type(text, { delay: 10 })
  await page.locator('[data-action="composer-submit"]').click()
}

function sessionIdFromUrl(url) {
  const match = url.match(/\/session\/(ses_[A-Za-z0-9]+)/)
  if (!match) throw new Error(`no session id in ${url}`)
  return match[1]
}

async function waitForIdle(page, timeoutMs) {
  await page.waitForURL(/\/session\//, { timeout: 30000 })
  const sid = sessionIdFromUrl(page.url())
  const deadline = Date.now() + timeoutMs
  let sawRunning = false
  while (Date.now() < deadline) {
    const active = await page.request.get(BASE + "/api/session/active")
    const body = await active.json()
    const running = Boolean(body?.data?.[sid])
    if (running) sawRunning = true
    if (sawRunning && !running) return sid
    await page.waitForTimeout(400)
  }
  throw new Error(`session ${sid} did not settle`)
}

async function expandTree(page) {
  const tree = page.locator('[data-component="session-agent-tree"]')
  await tree.waitFor({ timeout: 20000 })
  const show = page.getByRole("button", { name: "Show the session tree" })
  if (await show.count()) await show.click()
  await page.getByRole("button", { name: "Hide the session tree" }).waitFor({ timeout: 10000 })
}

const demos = {
  "01-home-and-composer": async (page) => {
    await openHome(page)
    await page.waitForTimeout(1600)
    await openNewSession(page)
    await page.waitForTimeout(900)
    await page.getByRole("button", { name: /DeepSeek Flash Latest|Choose model/i }).first().click({ force: true })
    await page.getByPlaceholder("Search models").waitFor()
    await page.waitForTimeout(2200)
    await page.keyboard.press("Escape")
  },
  "02-live-llm-turn": async (page) => {
    await openHome(page)
    await openNewSession(page)
    await typeAndSend(page, "Do not use tools. Reply with exactly: Escape Agent is ready.")
    await waitForIdle(page, 90000)
    await page.getByText("Escape Agent is ready.").first().waitFor({ timeout: 15000 })
  },
  "03-subagent-explore": async (page) => {
    await openHome(page)
    await openNewSession(page)
    await typeAndSend(
      page,
      'Call the subagent tool immediately. Spawn agent explore with description "list crates" and prompt "List the directory names under crates/ and reply with that list only." Wait for the child result, then reply with the crate names. Do not list crates yourself.',
    )
    await waitForIdle(page, 180000)
    await expandTree(page)
    await page.getByText("explore").first().waitFor({ timeout: 15000 })
    await page.waitForTimeout(1600)
  },
  "04-coordinator-steward": async (page) => {
    await openHome(page)
    await openNewSession(page)
    await typeAndSend(
      page,
      'Call the subagent tool immediately. Spawn agent steward with description "lane organizer" and prompt "Reply with one sentence describing your coordinator role. Do not run cargo or edit files." Wait for the child, then quote its reply.',
    )
    await waitForIdle(page, 180000)
    await expandTree(page)
    await page.getByText("steward").first().waitFor({ timeout: 15000 })
    await page.waitForTimeout(1600)
  },
  "05-observer-and-settings": async (page) => {
    await openHome(page)
    await page.getByRole("button", { name: "Settings" }).click()
    await page.getByRole("tab", { name: "Providers" }).click()
    await page.getByText("Fireworks AI").first().waitFor()
    await page.waitForTimeout(1200)
    await page.getByRole("tab", { name: "Models" }).click()
    await page.getByText("Catalog").first().waitFor()
    await page.waitForTimeout(1200)
    await page.getByRole("tab", { name: "Subagents" }).click()
    await page.getByText("Subagents enabled").first().waitFor()
    await page.waitForTimeout(1200)
    await page.getByRole("tab", { name: "Observer" }).click()
    await page.getByText("Observer enabled").first().waitFor()
    await page.waitForTimeout(1400)
    await page.getByRole("tab", { name: "Lanes" }).click()
    await page.waitForTimeout(1000)
    await page.getByRole("tab", { name: "Memory" }).click()
    await page.waitForTimeout(1000)
  },
}

const names = only ? [only] : Object.keys(demos)
for (const name of names) {
  if (!demos[name]) {
    console.error("unknown demo", name)
    process.exit(1)
  }
  await record(name, demos[name])
}

await browser.close()
