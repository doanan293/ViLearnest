import { useEffect, useRef } from "react";

/**
 * Takes over what somebody typed, or the browser filled in, before the page answered. React does
 * not hear of it: the field shows the text, but the form would call it empty.
 */
export function useEarlyValue(value: string, onValue: (value: string) => void) {
  const input = useRef<HTMLInputElement>(null);
  const first = useRef({ value, onValue });

  useEffect(() => {
    const typed = input.current?.value;
    if (typed && typed !== first.current.value) first.current.onValue(typed);
  }, []);

  return input;
}
