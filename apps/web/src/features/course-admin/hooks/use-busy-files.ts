import { useState } from "react";

/** Whether any file field of a form still works. The form must not be saved before it ends. */
export function useBusyFiles() {
  const [count, setCount] = useState(0);

  return {
    isBusy: count > 0,
    onBusyChange: (isBusy: boolean) => setCount((current) => current + (isBusy ? 1 : -1)),
  };
}
