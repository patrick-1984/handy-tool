import { describe, expect, test } from "bun:test";
import {
  cropPixels,
  drawCrop,
  FULL_CROP,
  isFull,
  minSize,
  moveCrop,
  moveEdge,
} from "./cropMath";
import type { CropRect } from "@/bindings";

const min = minSize(1000, 1000);

/** What the backend accepts (visual/frame.rs, CropRect::checked). */
const accepted = (c: CropRect) =>
  c.x >= 0 &&
  c.y >= 0 &&
  c.w >= 0.02 &&
  c.h >= 0.02 &&
  c.x + c.w <= 1 &&
  c.y + c.h <= 1;

// Rule VCAP-007: only the marked area is kept, so it has to be exact.
describe("the marked area", () => {
  test("leaving out the left third keeps the other two thirds", () => {
    const crop = moveEdge(FULL_CROP, "left", 1 / 3, min);
    expect(cropPixels(crop, 900, 600)).toEqual({ width: 600, height: 600 });
  });

  test("a pixel only partly inside stays out", () => {
    const crop = { x: 0.1005, y: 0, w: 0.5, h: 1 };
    // 100.5 to 600.5 of 1000: the pixels 101 to 599.
    expect(cropPixels(crop, 1000, 100)).toEqual({ width: 499, height: 100 });
  });

  test("an edge stops at the window and before the opposite edge", () => {
    const crop: CropRect = { x: 0.2, y: 0.2, w: 0.5, h: 0.5 };
    expect(moveEdge(crop, "left", -3, min).x).toBe(0);
    expect(moveEdge(crop, "right", 3, min)).toMatchObject({ x: 0.2, w: 0.8 });
    const thin = moveEdge(crop, "left", 0.99, min);
    expect(thin.w).toBeCloseTo(min.w, 10);
    expect(thin.x + thin.w).toBeCloseTo(0.7, 10);
    expect(moveEdge(crop, "bottom", 0, min).h).toBeCloseTo(min.h, 10);
  });

  test("moving it keeps its size and stops at the window's edge", () => {
    const crop: CropRect = { x: 0.2, y: 0.2, w: 0.5, h: 0.25 };
    expect(moveCrop(crop, 9, -9)).toEqual({ x: 0.5, y: 0, w: 0.5, h: 0.25 });
    expect(moveCrop(FULL_CROP, 0.3, 0.3)).toEqual(FULL_CROP);
  });

  test("it can be drawn from any corner to any other", () => {
    const a = { x: 0.75, y: 0.25 };
    const b = { x: 0.25, y: 0.5 };
    expect(drawCrop(a, b, min)).toEqual({ x: 0.25, y: 0.25, w: 0.5, h: 0.25 });
    expect(drawCrop(b, a, min)).toEqual(drawCrop(a, b, min));
  });

  test("a line drawn at the edge becomes the smallest area, inside the window", () => {
    const crop = drawCrop({ x: 1, y: 0.5 }, { x: 1, y: 0.5 }, min);
    expect(crop.w).toBeCloseTo(min.w, 10);
    expect(accepted(crop)).toBe(true);
  });

  test("the smallest area of a tiny window still has 16 pixels a side", () => {
    for (const size of [20, 33, 150, 640, 5000]) {
      const smallest = minSize(size, size);
      const crop = drawCrop(
        { x: 0.37, y: 0.61 },
        { x: 0.37, y: 0.61 },
        smallest,
      );
      const pixels = cropPixels(crop, size, size);
      expect(pixels.width).toBeGreaterThanOrEqual(16);
      expect(pixels.height).toBeGreaterThanOrEqual(16);
    }
    // Smaller than that cannot be cut at all.
    expect(minSize(10, 10)).toEqual({ w: 1, h: 1 });
  });

  test("whatever is dragged, the backend accepts the result", () => {
    let seed = 7;
    const random = () => {
      seed = (seed * 16807) % 2147483647;
      return (seed / 2147483647) * 1.4 - 0.2;
    };
    let crop = FULL_CROP;
    for (let i = 0; i < 20000; i++) {
      const step = i % 6;
      if (step === 0)
        crop = drawCrop(
          { x: random(), y: random() },
          { x: random(), y: random() },
          min,
        );
      else if (step === 1) crop = moveCrop(crop, random(), random());
      else
        crop = moveEdge(
          crop,
          (["left", "top", "right", "bottom"] as const)[step - 2],
          random(),
          min,
        );
      if (!accepted(crop)) throw new Error(JSON.stringify(crop));
    }
  });

  test("the whole window is known as such", () => {
    expect(isFull(FULL_CROP)).toBe(true);
    expect(isFull({ x: 0, y: 0, w: 1, h: 0.99 })).toBe(false);
  });
});
