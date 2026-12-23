import type { CropRect } from "@/bindings";

/**
 * The marked area of a window, as shares of its picture (0 to 1). Pure, so the
 * rules of the crop frame can be tested without a window.
 */
export type Edge = "left" | "top" | "right" | "bottom";
export type Point = { x: number; y: number };
export type MinSize = { w: number; h: number };

export const FULL_CROP: CropRect = { x: 0, y: 0, w: 1, h: 1 };

/** The backend refuses less than 2 % or 16 pixels a side (visual/frame.rs);
 *  a little more here, so that rounding never ends up below that. */
const MIN_SHARE = 0.03;
const MIN_PIXELS = 18;

const clamp = (value: number, low: number, high: number) =>
  Math.min(high, Math.max(low, value));

/** The smallest area that can be marked in a window of this size. */
export const minSize = (width: number, height: number): MinSize => {
  const share = (pixels: number) =>
    clamp(MIN_PIXELS / Math.max(1, pixels), MIN_SHARE, 1);
  return { w: share(width), h: share(height) };
};

/** One edge dragged to a place; it stops at the window and at the smallest size. */
export const moveEdge = (
  crop: CropRect,
  edge: Edge,
  to: number,
  min: MinSize,
): CropRect => {
  const right = crop.x + crop.w;
  const bottom = crop.y + crop.h;
  switch (edge) {
    case "left": {
      const x = clamp(to, 0, Math.max(0, right - min.w));
      return { ...crop, x, w: Math.min(right - x, 1 - x) };
    }
    case "top": {
      const y = clamp(to, 0, Math.max(0, bottom - min.h));
      return { ...crop, y, h: Math.min(bottom - y, 1 - y) };
    }
    case "right":
      return { ...crop, w: clamp(to - crop.x, min.w, 1 - crop.x) };
    case "bottom":
      return { ...crop, h: clamp(to - crop.y, min.h, 1 - crop.y) };
  }
};

/** The whole area moved; its size stays. */
export const moveCrop = (crop: CropRect, dx: number, dy: number): CropRect => ({
  ...crop,
  x: clamp(crop.x + dx, 0, 1 - crop.w),
  y: clamp(crop.y + dy, 0, 1 - crop.h),
});

/** A new area drawn from one corner to the opposite one, in any direction. */
export const drawCrop = (from: Point, to: Point, min: MinSize): CropRect => {
  const side = (a: number, b: number, least: number): [number, number] => {
    const length = clamp(Math.abs(clamp(a, 0, 1) - clamp(b, 0, 1)), least, 1);
    const start = clamp(Math.min(a, b), 0, 1 - length);
    return [start, length];
  };
  const [x, w] = side(from.x, to.x, min.w);
  const [y, h] = side(from.y, to.y, min.h);
  return { x, y, w, h };
};

/** Its size in pixels of the window, as the backend cuts it: a pixel that is
 *  only partly inside stays out (CropRect::pixels in visual/frame.rs). */
export const cropPixels = (crop: CropRect, width: number, height: number) => {
  const side = (start: number, length: number, size: number) => {
    const first = Math.max(0, Math.ceil(start * size - 1e-6));
    const end = Math.min(size, Math.floor((start + length) * size + 1e-6));
    return Math.max(0, end - first);
  };
  return {
    width: side(crop.x, crop.w, width),
    height: side(crop.y, crop.h, height),
  };
};

export const isFull = (crop: CropRect) =>
  crop.x === 0 && crop.y === 0 && crop.w === 1 && crop.h === 1;

export const contains = (crop: CropRect, point: Point) =>
  point.x >= crop.x &&
  point.x <= crop.x + crop.w &&
  point.y >= crop.y &&
  point.y <= crop.y + crop.h;
