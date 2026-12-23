import React, { useRef } from "react";
import { useTranslation } from "react-i18next";
import type { CropRect } from "@/bindings";
import {
  contains,
  drawCrop,
  isFull,
  moveCrop,
  moveEdge,
  type Edge,
  type MinSize,
  type Point,
} from "./cropMath";

/** Pixels the pointer has to travel before a press becomes a new area. */
const DRAG_STARTS = 6;

const EDGES: Edge[] = ["left", "top", "right", "bottom"];
const CORNERS: [Edge, Edge][] = [
  ["left", "top"],
  ["right", "top"],
  ["left", "bottom"],
  ["right", "bottom"],
];

type Drag =
  | { kind: "draw" | "move"; from: Point; at: Point; crop: CropRect }
  | { kind: "edges"; edges: Edge[] };

interface Props {
  src: string;
  alt: string;
  crop: CropRect;
  min: MinSize;
  onChange: (crop: CropRect) => void;
}

/**
 * The preview with the crop frame. With the mouse: draw an area, move it, or
 * drag an edge or a corner. With the keyboard: each edge is a slider.
 */
export const CropBox: React.FC<Props> = ({ src, alt, crop, min, onChange }) => {
  const { t } = useTranslation();
  const boxRef = useRef<HTMLDivElement>(null);
  const drag = useRef<Drag | null>(null);

  const pointOf = (e: React.PointerEvent): Point => {
    const box = boxRef.current!.getBoundingClientRect();
    return {
      x: (e.clientX - box.left) / box.width,
      y: (e.clientY - box.top) / box.height,
    };
  };

  const start = (e: React.PointerEvent, edges?: Edge[]) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    // The box follows the pointer from here on, also outside of it.
    boxRef.current?.setPointerCapture(e.pointerId);
    if (edges) {
      drag.current = { kind: "edges", edges };
      return;
    }
    const at = pointOf(e);
    drag.current = {
      // The whole window cannot be moved, so a drag on it draws a new area.
      kind: !isFull(crop) && contains(crop, at) ? "move" : "draw",
      from: { x: e.clientX, y: e.clientY },
      at,
      crop,
    };
  };

  const move = (e: React.PointerEvent) => {
    const now = drag.current;
    if (!now) return;
    const to = pointOf(e);
    if (now.kind === "edges") {
      onChange(
        now.edges.reduce(
          (area, edge) =>
            moveEdge(
              area,
              edge,
              edge === "left" || edge === "right" ? to.x : to.y,
              min,
            ),
          crop,
        ),
      );
    } else if (now.kind === "move") {
      onChange(moveCrop(now.crop, to.x - now.at.x, to.y - now.at.y));
    } else if (
      Math.hypot(e.clientX - now.from.x, e.clientY - now.from.y) >= DRAG_STARTS
    ) {
      onChange(drawCrop(now.at, to, min));
    }
  };

  const end = () => {
    drag.current = null;
  };

  const place: Record<Edge, number> = {
    left: crop.x,
    top: crop.y,
    right: crop.x + crop.w,
    bottom: crop.y + crop.h,
  };

  const onKey = (e: React.KeyboardEvent, edge: Edge) => {
    const step = e.shiftKey ? 0.1 : 0.01;
    const to = {
      ArrowLeft: place[edge] - step,
      ArrowUp: place[edge] - step,
      ArrowRight: place[edge] + step,
      ArrowDown: place[edge] + step,
      Home: 0,
      End: 1,
    }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    onChange(moveEdge(crop, edge, to, min));
  };

  const pct = (share: number) => `${share * 100}%`;

  return (
    // Left is left here in every language: it is a picture of the screen.
    <div
      ref={boxRef}
      dir="ltr"
      className="relative w-fit mx-auto select-none touch-none cursor-crosshair"
      onPointerDown={start}
      onPointerMove={move}
      onPointerUp={end}
      onPointerCancel={end}
      onLostPointerCapture={end}
    >
      <img
        src={src}
        alt={alt}
        draggable={false}
        className="block max-w-full max-h-[44vh] rounded-sm"
      />
      {/* What is left out is dark; the shadow is clipped at the picture. */}
      <div className="absolute inset-0 overflow-hidden rounded-sm pointer-events-none">
        <div
          className="absolute border-2 border-accent shadow-[0_0_0_9999px_rgb(0_0_0/0.6)]"
          style={{
            left: pct(crop.x),
            top: pct(crop.y),
            width: pct(crop.w),
            height: pct(crop.h),
          }}
        />
      </div>
      {EDGES.map((edge) => {
        const upright = edge === "left" || edge === "right";
        return (
          <div
            key={edge}
            role="slider"
            tabIndex={0}
            aria-label={t(`settings.videoCapture.chooser.edges.${edge}`)}
            aria-orientation={upright ? "horizontal" : "vertical"}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(place[edge] * 100)}
            aria-valuetext={`${Math.round(place[edge] * 100)} %`}
            onKeyDown={(e) => onKey(e, edge)}
            onPointerDown={(e) => start(e, [edge])}
            className={`absolute flex items-center justify-center rounded-sm ${
              upright
                ? "w-4 -translate-x-1/2 cursor-ew-resize"
                : "h-4 -translate-y-1/2 cursor-ns-resize"
            }`}
            style={
              upright
                ? {
                    left: pct(place[edge]),
                    top: pct(crop.y),
                    height: pct(crop.h),
                  }
                : {
                    top: pct(place[edge]),
                    left: pct(crop.x),
                    width: pct(crop.w),
                  }
            }
          >
            <span
              className={`rounded-full bg-accent border border-surface ${
                upright ? "w-1.5 h-7 max-h-full" : "h-1.5 w-7 max-w-full"
              }`}
            />
          </div>
        );
      })}
      {/* The corners are for the mouse; with keys, two edges do the same. */}
      {CORNERS.map(([side, end]) => (
        <span
          key={side + end}
          aria-hidden
          onPointerDown={(e) => start(e, [side, end])}
          className={`absolute w-4 h-4 -translate-x-1/2 -translate-y-1/2 flex items-center justify-center ${
            (side === "left") === (end === "top")
              ? "cursor-nwse-resize"
              : "cursor-nesw-resize"
          }`}
          style={{ left: pct(place[side]), top: pct(place[end]) }}
        >
          <span className="w-2.5 h-2.5 rounded-full bg-accent border border-surface" />
        </span>
      ))}
    </div>
  );
};
