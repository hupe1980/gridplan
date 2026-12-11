import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../../crates/gridplan/report/page.css";
import "./desk.css";
import { AreaPage } from "./AreaPage";
import { StreetPage } from "./StreetPage";

/** The study a path names, if it names one. */
function street(path: string) {
  const name = /^\/street\/([^/]+)$/.exec(path)?.[1];
  try {
    return name && decodeURIComponent(name);
  } catch {
    return name;
  }
}

const file = street(location.pathname);
const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <StrictMode>
      <header>
        <p>
          <a href="/">
            <b>gridplan</b>
          </a>
        </p>
      </header>
      <main>{file ? <StreetPage file={file} /> : <AreaPage />}</main>
    </StrictMode>,
  );
