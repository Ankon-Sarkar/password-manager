import { useEffect, useRef } from "react";
import { useAuthStore } from "../stores/auth-store";

const DEFAULT_TIMEOUT = 5 * 60 * 1000;

export function useAutoLock() {
  const lock = useAuthStore((s) => s.lock);
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    const resetTimer = () => {
      if (timerRef.current) {
        clearTimeout(timerRef.current);
      }
      if (isAuthenticated) {
        timerRef.current = setTimeout(() => {
          lock();
        }, DEFAULT_TIMEOUT);
      }
    };

    if (!isAuthenticated) {
      if (timerRef.current) {
        clearTimeout(timerRef.current);
        timerRef.current = null;
      }
      return;
    }

    resetTimer();

    const events = ["mousemove", "keydown", "click", "scroll"];
    for (const event of events) {
      document.addEventListener(event, resetTimer);
    }

    return () => {
      if (timerRef.current) {
        clearTimeout(timerRef.current);
      }
      for (const event of events) {
        document.removeEventListener(event, resetTimer);
      }
    };
  }, [isAuthenticated, lock]);
}
