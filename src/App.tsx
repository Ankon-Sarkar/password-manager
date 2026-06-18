import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import { useEffect, useState } from "react";
import LoginPage from "./pages/LoginPage";
import RegisterPage from "./pages/RegisterPage";
import VaultPage from "./pages/VaultPage";
import { useAuthStore } from "./stores/auth-store";
import { invoke } from "@tauri-apps/api/core";

function App() {
  const isAuthenticated = useAuthStore((s) => s.isAuthenticated);
  const [hasVault, setHasVault] = useState<boolean | null>(null);

  useEffect(() => {
    invoke<boolean>("vault_exists")
      .then((exists) => setHasVault(exists))
      .catch(() => setHasVault(false));
  }, []);

  if (hasVault === null) {
    return (
      <div className="flex items-center justify-center h-screen bg-gray-50 dark:bg-gray-950">
        <div className="text-gray-500 dark:text-gray-400">Loading...</div>
      </div>
    );
  }

  return (
    <BrowserRouter>
      <Routes>
        <Route
          path="/"
          element={
            isAuthenticated ? (
              <Navigate to="/vault" replace />
            ) : hasVault ? (
              <Navigate to="/login" replace />
            ) : (
              <Navigate to="/register" replace />
            )
          }
        />
        <Route
          path="/login"
          element={
            isAuthenticated ? <Navigate to="/vault" replace /> : <LoginPage />
          }
        />
        <Route
          path="/register"
          element={
            isAuthenticated ? <Navigate to="/vault" replace /> : <RegisterPage />
          }
        />
        <Route
          path="/vault"
          element={
            isAuthenticated ? <VaultPage /> : <Navigate to="/" replace />
          }
        />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  );
}

export default App;
