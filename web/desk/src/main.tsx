import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./design/gridplan.css";
import { AreaPage } from "./AreaPage";
import { Gallery } from "./Gallery";
import { Bar, Failed, Page, viewOf } from "./parts";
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
const view = viewOf(location.pathname);
// Every part in every state on invented data, at `/?gallery`; it reads nothing from the service.
const gallery = location.pathname === "/" && new URLSearchParams(location.search).has("gallery");
// Nor does it write: what is sent from it fails as if the service did not answer.
if (gallery) globalThis.fetch = () => Promise.reject(new TypeError("Die Galerie fragt den Dienst nicht."));
const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <StrictMode>
      {gallery ? (
        <Gallery />
      ) : file ? (
        <StreetPage file={file} />
      ) : view ? (
        <AreaPage view={view} />
      ) : (
        <>
          <Bar kept="" />
          <Page>
            <Failed what="Diese Seite gibt es nicht." next={<a href="/">Zur Übersicht</a>} />
          </Page>
        </>
      )}
    </StrictMode>,
  );
