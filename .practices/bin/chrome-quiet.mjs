// The flags of a headless Chrome that writes little (common/scratch.md): no component downloads, no copy of
// the app. Measured on 2026-11-30, five paired 14 s starts: 132 MB written to the internal disk with a fresh
// profile and without them, 33 MB with them; the renders were the same, pixel for pixel, on six boards.
export const QUIET = ["--disable-component-update", "--disable-background-networking",
  "--disable-features=MacAppCodeSignClone,OptimizationGuideModelDownloading,OptimizationHints,OptimizationTargetPrediction"];
