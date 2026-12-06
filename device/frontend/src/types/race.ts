export type RaceStatusName = "ready" | "staging" | "racing" | "done";

export interface RaceStatus {
  pilot: string;
  lines: { pilot: string; clock: string; laps: string };
  stopwatch_running: boolean;
  timer: { connected: boolean; error: string | null };
  heat: {
    status: RaceStatusName;
    pilot: string | null;
    laps: number;
    last_lap: string | null;
    best_lap: string | null;
    finished: boolean;
  };
  /** The text is switched on and a font was found */
  burning: boolean;
  font: string | null;
  replay: {
    seconds: number;
    playing: boolean;
    last_clip: string | null;
    error: string | null;
  };
  download: Download | null;
  /** The text is being drawn into the video right now */
  drawing: boolean;
  generation: number;
}

export interface Download {
  name: string;
  token: string;
  /** Empty while the box has no address */
  url: string;
}
