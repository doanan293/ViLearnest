import { useEffect, useState } from "react";
import { readReturnPath } from "@/lib/return-path";

/**
 * The page to go back to after signing in. The address holds it, and is read after the first
 * paint, so that the form is part of the page that was prepared ahead.
 */
export function useReturnPath() {
  const [path, setPath] = useState("/");
  useEffect(() => setPath(readReturnPath(window.location.search)), []);
  return path;
}
