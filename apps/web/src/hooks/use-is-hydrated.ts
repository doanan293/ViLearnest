import { useSyncExternalStore } from "react";

const subscribe = () => () => {};

/**
 * Whether the page answers yet. Until then the browser would send a form by itself: the page loads
 * again, and what was typed is lost. A submit button therefore waits for this.
 */
export function useIsHydrated() {
  return useSyncExternalStore(
    subscribe,
    () => true,
    () => false,
  );
}
