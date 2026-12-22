function icon(path: string) {
  return function Icon() {
    return (
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path d={path} />
      </svg>
    );
  };
}
export const AudioLines = icon("M3 9v6M7 4v16M11 7v10M15 2v20M19 7v10M23 10v4");
export const Mic = icon(
  "M9 5a3 3 0 0 1 6 0v7a3 3 0 0 1-6 0zM5 11v1a7 7 0 0 0 14 0v-1M12 19v3M9 22h6",
);

export const Cable = icon(
  "M5 3v4m5-4v4M3 7h9v3a4.5 4.5 0 0 1-9 0zM7.5 15v1a5 5 0 0 0 10 0V8m-2 0h4V3h-4z",
);
export const GripVertical = icon("M9 5v1m6-1v1M9 12v1m6-1v1M9 19v1m6-1v1");
export const Route = icon(
  "M3 7h12a4 4 0 0 1 0 8H9a3 3 0 0 0 0 6h8M7 3 3 7l4 4",
);
export const Power = icon("M12 2v10M7 5a9 9 0 1 0 10 0");
export const Save = icon("M3 3h14l4 4v14H3zM8 3v6h8V3M7 21v-8h10v8");
export const X = icon("M6 6l12 12M18 6 6 18");
export const Plus = icon("M4 12h16M12 4v16");
export const Pin = icon("M12 17v5M5 17h14v-1.8l-2-2V7h1V5H6v2h1v6.2l-2 2z");
export const PanelLeft = icon("M3 4h18v16H3zM9 4v16");
export const LayoutGrid = icon("M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z");
export const FolderOpen = icon("M3 19V5h7l2 3h8v3M3 19l3-8h16l-3 8z");
export const Headphones = icon(
  "M3 16v-4a9 9 0 1 1 18 0v4M3 14h5v7H5l-2-2zM21 14h-5v7h3l2-2z",
);
export const Settings2 = icon(
  "M3 7h4m5 0h9M3 17h10m5 0h3M7 5h5v4H7zM13 15h5v4h-5z",
);
export const RefreshCw = icon(
  "M21 12a9 9 0 0 1-15.4 6.4L3 16M3 12a9 9 0 0 1 15.4-6.4L21 8M21 3v5h-5M3 21v-5h5",
);
export const Play = icon("M6 4l14 8-14 8z");
