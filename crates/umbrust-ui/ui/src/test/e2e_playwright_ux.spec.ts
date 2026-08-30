import { test, expect } from '@playwright/test';

test.describe('Exhaustive Manual QA Walkthrough & Visual Verification', () => {
  test('Full end-to-end interactive journey across all UI screens', async ({ page }) => {
    // 1. Visit Web Studio UI Control Plane
    await page.goto('http://127.0.0.1:3333');

    // 2. Unauthenticated Screen State & Login Flow
    await expect(page.getByText('Authenticate to Umbrust Studio')).toBeVisible();
    await page.getByPlaceholder('••••••••••••').fill('secretPassword123');
    await page.getByRole('button', { name: 'Authenticate Session' }).click();

    // 3. Visual & Structural Invariants (Authenticated)
    await expect(page.getByText('CLUSTER THROUGHPUT')).toBeVisible();
    const bodyBg = await page.evaluate(() => window.getComputedStyle(document.body).backgroundColor);
    expect(bodyBg).toBe('rgb(15, 23, 42)'); // Strict #0F172A

    // 4. Header & Sidebar Invariants
    await expect(page.getByText('Umbrust Studio')).toBeVisible();
    await expect(page.getByText('v0.1.0 • Control Plane')).toBeVisible();
    await expect(page.getByText('ACTIVE TOKIO WORKERS')).toBeVisible();
    await expect(page.getByText('REDIS STREAMS LAG')).toBeVisible();
    await expect(page.getByText('TWO-TIER BLOOM DEDUP')).toBeVisible();

    // 5. Studio Flow Visual Pipeline IDE
    await page.getByRole('button', { name: 'Studio Flow IDE' }).click();
    await expect(page.getByText('Enterprise Spider Flow IDE')).toBeVisible();

    // 6. Test +New Pipeline creation dialog
    page.on('dialog', async (dialog) => {
      expect(dialog.message()).toContain('Enter New Pipeline Name');
      await dialog.accept('Live Manual QA Scraper');
    });
    await page.getByRole('button', { name: '+New Pipeline' }).click();
    await expect(page.getByText('JSONL Stream Sink')).toBeVisible();

    // 7. Add Custom Nodes (+CDP Solver & +Guard)
    await page.getByRole('button', { name: '+CDP Solver' }).click();
    await expect(page.getByText('Turnstile CDP Solver')).toBeVisible();

    await page.getByRole('button', { name: '+Guard' }).click();
    await expect(page.getByText('Strict Schema Guard')).toBeVisible();

    // 8. Save Pipeline
    await page.getByRole('button', { name: 'Save Pipeline' }).click();
    await expect(page.getByText('Saved to SeaORM')).toBeVisible();

    // 9. Run Test Batch Execution
    await page.getByRole('button', { name: 'Run Test Batch' }).click();
    await expect(page.getByText(/Pipeline dispatched/i)).toBeVisible();

    // 10. DOM Inspector & RAG Markdown Extractor
    await page.getByRole('button', { name: 'DOM Inspector' }).click();
    await expect(page.getByText('Live Zero-Copy DOM Inspector & RAG Extractor')).toBeVisible();
    await expect(page.getByPlaceholder('https://quotes.toscrape.com')).toBeVisible();
    await page.getByRole('button', { name: 'Inspect DOM' }).click();

    // 11. Crawl Jobs & High-Throughput Terminal
    await page.getByRole('button', { name: 'Crawl Jobs & Logs' }).click();
    await expect(page.getByText('Active & Historical Pipeline Runs')).toBeVisible();
    await expect(page.getByText('Export All JSONL')).toBeVisible();

    // 12. Dead Letter Queue (DLQ) Quarantine
    await page.getByRole('button', { name: 'Dead Letter Queue' }).click();
    await expect(page.getByText('task-dlq-90148')).toBeVisible();
    await expect(page.getByText('Purge All Quarantined')).toBeVisible();

    // 13. RBAC Role-Based Access Control
    await page.getByRole('button', { name: 'RBAC Access Control' }).click();
    await expect(page.getByText('Enterprise Role-Based Access Control (RBAC) & Audit Trails')).toBeVisible();
    await expect(page.getByText('Invite Team Member')).toBeVisible();

    // 14. Command Palette Modal (Cmd+K)
    await page.getByRole('button', { name: 'Quick jump...' }).click();
    await expect(page.getByPlaceholder('Type a command or jump to view...')).toBeVisible();
    await page.keyboard.press('Escape');

    // 15. Logout Flow
    await page.getByRole('button', { name: 'Terminate Session' }).click();
    await expect(page.getByText('Authentication Required')).toBeVisible();
  });
});
