import {
  CheckCircle2,
  Database,
  Download,
  FileJson,
  FileText,
  Upload,
  X,
} from "lucide-react";
import { useRef, useState } from "react";
import type { ExportBundle, ImportSummary } from "@/api/client";
import {
  downloadFileExport,
  useImportGedcom,
  useImportJson,
} from "@/api/phase3";
import { Button } from "@/components/ui/button";

interface DataPortabilityModalProps {
  open: boolean;
  onClose: () => void;
}

export function DataPortabilityModal({
  open,
  onClose,
}: DataPortabilityModalProps) {
  const importJson = useImportJson();
  const importGedcom = useImportGedcom();
  const jsonInputRef = useRef<HTMLInputElement | null>(null);
  const gedcomInputRef = useRef<HTMLInputElement | null>(null);

  const [exporting, setExporting] = useState<"json" | "gedcom" | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const [summary, setSummary] = useState<{
    kind: "JSON" | "GEDCOM";
    data: ImportSummary;
  } | null>(null);

  if (!open) return null;

  async function handleExport(kind: "json" | "gedcom") {
    setLocalError(null);
    setExporting(kind);
    try {
      if (kind === "json") {
        await downloadFileExport(
          "/api/v1/data/export/json",
          "my-ties-backup.json",
        );
      } else {
        await downloadFileExport(
          "/api/v1/data/export/gedcom",
          "my-ties-family.ged",
        );
      }
    } catch (err) {
      setLocalError(err instanceof Error ? err.message : "Export failed.");
    } finally {
      setExporting(null);
    }
  }

  async function handleJsonFile(file: File | undefined) {
    if (!file) return;
    setLocalError(null);
    setSummary(null);
    try {
      const text = await file.text();
      const parsed = JSON.parse(text) as ExportBundle;
      const result = await importJson.mutateAsync(parsed);
      setSummary({ kind: "JSON", data: result });
    } catch (err) {
      setLocalError(
        err instanceof Error ? err.message : "Failed to parse JSON backup.",
      );
    }
  }

  async function handleGedcomFile(file: File | undefined) {
    if (!file) return;
    setLocalError(null);
    setSummary(null);
    try {
      const text = await file.text();
      const result = await importGedcom.mutateAsync(text);
      setSummary({ kind: "GEDCOM", data: result });
    } catch (err) {
      setLocalError(
        err instanceof Error ? err.message : "Failed to import GEDCOM file.",
      );
    }
  }

  const errorMessage =
    localError ?? importJson.error?.message ?? importGedcom.error?.message;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-[1px]"
      role="dialog"
      aria-modal="true"
      aria-labelledby="data-modal-title"
    >
      <div className="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-xl border border-border bg-card shadow-xl">
        <div className="flex items-center justify-between border-b border-border px-5 py-4">
          <div className="flex items-center gap-2">
            <Database className="h-4 w-4 text-primary" />
            <div>
              <h2
                id="data-modal-title"
                className="text-base font-semibold text-foreground"
              >
                Backup &amp; Portability
              </h2>
              <p className="text-xs text-muted-foreground">
                Export or import your graph as lossless JSON or standard GEDCOM.
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md p-1 text-muted-foreground hover:bg-accent hover:text-foreground cursor-pointer"
            aria-label="Close"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="space-y-5 p-5">
          {errorMessage && (
            <div
              role="alert"
              className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
            >
              {errorMessage}
            </div>
          )}

          {summary && (
            <div className="rounded-lg border border-primary/30 bg-accent p-3 text-xs text-accent-foreground">
              <div className="flex items-center gap-1.5 font-semibold">
                <CheckCircle2 className="h-4 w-4 text-primary" />
                {summary.kind} import complete
              </div>
              <p className="mt-1">
                Imported {summary.data.people_imported} people,{" "}
                {summary.data.unions_imported} unions,{" "}
                {summary.data.union_children_imported} parent–child links,{" "}
                {summary.data.relationships_imported} social/dating ties,{" "}
                {summary.data.circles_imported} circles, and{" "}
                {summary.data.events_imported} life events.
              </p>
            </div>
          )}

          {/* Export */}
          <div className="space-y-2.5">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              Export
            </h3>
            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              <div className="flex flex-col justify-between gap-3 rounded-lg border border-border p-3.5">
                <div>
                  <div className="flex items-center gap-1.5 text-sm font-medium text-foreground">
                    <FileJson className="h-4 w-4 text-primary" />
                    My Ties JSON
                  </div>
                  <p className="mt-1 text-xs text-muted-foreground">
                    Full lossless backup including family, dating &amp; social
                    ties, circles, and life events.
                  </p>
                </div>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={exporting !== null}
                  onClick={() => void handleExport("json")}
                >
                  <Download className="h-3.5 w-3.5" />
                  {exporting === "json" ? "Exporting..." : "Download .json"}
                </Button>
              </div>

              <div className="flex flex-col justify-between gap-3 rounded-lg border border-border p-3.5">
                <div>
                  <div className="flex items-center gap-1.5 text-sm font-medium text-foreground">
                    <FileText className="h-4 w-4 text-primary" />
                    GEDCOM 5.5.1
                  </div>
                  <p className="mt-1 text-xs text-muted-foreground">
                    Standard genealogy format compatible with Gramps, Ancestry,
                    and FamilySearch.
                  </p>
                </div>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={exporting !== null}
                  onClick={() => void handleExport("gedcom")}
                >
                  <Download className="h-3.5 w-3.5" />
                  {exporting === "gedcom" ? "Exporting..." : "Download .ged"}
                </Button>
              </div>
            </div>
          </div>

          {/* Import */}
          <div className="space-y-2.5 border-t border-border pt-4">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              Import &amp; Merge
            </h3>
            <p className="text-xs text-muted-foreground">
              Imports merge safely into your account with fresh IDs without
              overwriting your existing root profile.
            </p>
            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              <div>
                <input
                  ref={jsonInputRef}
                  type="file"
                  accept=".json,application/json"
                  className="hidden"
                  onChange={(e) => {
                    void handleJsonFile(e.target.files?.[0]);
                    e.target.value = "";
                  }}
                />
                <Button
                  type="button"
                  variant="secondary"
                  className="w-full"
                  disabled={importJson.isPending}
                  onClick={() => jsonInputRef.current?.click()}
                >
                  <Upload className="h-3.5 w-3.5" />
                  {importJson.isPending ? "Importing..." : "Import .json"}
                </Button>
              </div>

              <div>
                <input
                  ref={gedcomInputRef}
                  type="file"
                  accept=".ged,.gedcom,text/plain"
                  className="hidden"
                  onChange={(e) => {
                    void handleGedcomFile(e.target.files?.[0]);
                    e.target.value = "";
                  }}
                />
                <Button
                  type="button"
                  variant="secondary"
                  className="w-full"
                  disabled={importGedcom.isPending}
                  onClick={() => gedcomInputRef.current?.click()}
                >
                  <Upload className="h-3.5 w-3.5" />
                  {importGedcom.isPending ? "Importing..." : "Import .ged"}
                </Button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
