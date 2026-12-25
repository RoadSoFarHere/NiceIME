import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles/base.css";
import "./styles/pages.css";
import "./styles/pages-settings.css";
import "./styles/overlay.css";

const container = document.getElementById("root");
if (!container) {
  throw new Error("NiceIME: #root container is missing in index.html");
}

createRoot(container).render(<App />);
