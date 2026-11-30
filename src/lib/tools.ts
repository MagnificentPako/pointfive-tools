import type { CredentialKind, Tool } from "./api";

export const TOOLS: { id: Tool; name: string; description: string }[] = [
  {
    id: "stash",
    name: "Guild Stash Logs",
    description: "Fetch guild stash changes and send them to PointFive",
  },
];

export const CREDENTIALS: Record<
  CredentialKind,
  {
    name: string;
    description: string;
    link?: { url: string; label: string };
    warning?: string;
    steps?: string[];
  }
> = {
  session: {
    name: "PointFive account",
    description: "Your Discord sign-in to PointFive",
  },
  poe_session: {
    name: "PoE Session ID",
    description: "Path of Exile session ID from browser",
    link: {
      url: "https://www.pathofexile.com/my-account",
      label: "Open pathofexile.com and log in",
    },
    warning:
      "This is extremely sensitive data. Please check the code to see how it's used.",
  },
};
