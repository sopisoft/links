function watchTransition(event: PageSwapEvent | PageRevealEvent): void {
  const transition = event.viewTransition;
  if (!transition) return;

  void transition.ready.catch((error: unknown) => {
    if (error instanceof DOMException && error.message.includes("document being hidden")) return;
    console.error("View transition could not start", error);
  });
}

window.addEventListener("pageswap", watchTransition);
window.addEventListener("pagereveal", watchTransition);
