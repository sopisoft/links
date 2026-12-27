export async function loadPageContent(): Promise<void> {
  const targets = document.querySelectorAll<HTMLElement>("[data-page-fragment]");
  await Promise.all(Array.from(targets, loadFragment));
}

async function loadFragment(target: HTMLElement): Promise<void> {
  if (!target.dataset.pageFragment) return;

  const loading = target.querySelector<HTMLElement>("[data-loading]");
  const error = target.querySelector<HTMLElement>("[data-load-error]");
  target.setAttribute("aria-busy", "true");
  if (loading) loading.hidden = false;

  try {
    const response = await fetch(target.dataset.pageFragment, {
      redirect: "error",
      signal: AbortSignal.timeout(60_000),
    });
    if (!response.ok || !response.headers.get("content-type")?.startsWith("text/html")) {
      if (error) error.hidden = false;
      return;
    }
    const content = new DOMParser().parseFromString(await response.text(), "text/html");
    target.replaceChildren(...content.body.childNodes);
  } catch {
    if (error) error.hidden = false;
  } finally {
    if (loading) loading.hidden = true;
    target.removeAttribute("aria-busy");
  }
}
