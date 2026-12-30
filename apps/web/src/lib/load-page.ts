/** Loads a page from the server, and with that drops everything this tab remembers. */
export function loadPage(path: string) {
  window.location.assign(path);
}
