import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState } from "react";

interface AppProps {
  /** Reads the app version. By default it comes from the version in the Tauri config. */
  loadVersion?: () => Promise<string>;
}

export function App({ loadVersion = getVersion }: AppProps) {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    loadVersion().then(
      (value) => {
        if (current) setVersion(value);
      },
      (error: unknown) => {
        console.error("Could not read the app version.", error);
      },
    );
    return () => {
      current = false;
    };
  }, [loadVersion]);

  return (
    <main className="app">
      <h1>E6 Code</h1>
      {version !== null && <p>{`Version ${version}`}</p>}
    </main>
  );
}
