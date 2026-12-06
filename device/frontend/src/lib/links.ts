export const WEBSITE = "https://github.com/devilcg/aerorush-cast";
/** The guides are YStreamer's: AeroRush Cast works the same way */
export const DOCS = "https://ystreamer.yarosfpv.com/docs";
/** AeroRush Cast is a modified YStreamer (GPL-3.0) */
export const UPSTREAM = "https://github.com/YLabs-FPV/YStreamer";
export const SOURCE = "https://github.com/devilcg/aerorush-cast";
export const NEW_ISSUE = `${SOURCE}/issues/new/choose`;

export interface BugReportFields {
  version?: string;
  hardware?: string;
  power?: string;
  device?: string;
}

export function bugReportUrl(fields: BugReportFields): string {
  const query = new URLSearchParams({ template: "bug_report.yml" });
  for (const [id, value] of Object.entries(fields)) {
    if (value) query.set(id, value);
  }
  return `${SOURCE}/issues/new?${query}`;
}
