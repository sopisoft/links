document.addEventListener("click", (event) => {
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey ||
    !(event.target instanceof Element)
  )
    return;

  const link = event.target.closest<HTMLAnchorElement>("a[data-replace-navigation]");
  if (!link || link.target || link.origin !== location.origin) return;
  event.preventDefault();
  if (link.href !== location.href) location.replace(link.href);
});

document.addEventListener("submit", async (event) => {
  const form = event.target;
  const button = event.submitter;
  if (
    !(form instanceof HTMLFormElement) ||
    !form.hasAttribute("data-replace-language") ||
    !(button instanceof HTMLButtonElement) ||
    button.name !== "language"
  )
    return;

  event.preventDefault();
  for (const option of form.querySelectorAll("button")) option.disabled = true;
  try {
    const response = await fetch(form.action, {
      method: "POST",
      headers: { Accept: "application/json" },
      body: new URLSearchParams({ language: button.value }),
    });
    if (response.status === 204) {
      location.replace("/settings");
      return;
    }
  } catch {
    // Allow the browser's native submission if the request fails.
  }

  for (const option of form.querySelectorAll("button")) option.disabled = false;
  form.removeAttribute("data-replace-language");
  form.requestSubmit(button);
});
