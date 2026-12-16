import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { MiniPlayer } from "./components/MiniPlayer";
import "./index.css";

const params = new URLSearchParams(window.location.search);
const isMiniPlayer = params.get("view") === "mini-player";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isMiniPlayer ? <MiniPlayer /> : <App />}
  </React.StrictMode>
);
