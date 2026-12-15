import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { declarations, type Declaration } from "../test-support/css.ts";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

interface Palette {
  themes: Record<
    "dark" | "light",
    { colours: Record<string, { hex: string }> }
  >;
  repository_colours: {
    colours: { name: string; fill: string; deep: string }[];
  };
}

const palette = JSON.parse(
  read("../../docs/design/colour/palette.json"),
) as Palette;
const sheet = declarations(read("./values.css"));

const APPEARANCES = ["dark", "light"] as const;
// Any element marked with an appearance gets that theme's set: the page's root, and each half of a theme tile's preview
// in Settings (BD-005), which shows a theme other than the window's.
const appearanceBlock = (appearance: string) =>
  `[data-appearance="${appearance}"]`;
const REDUCED_TRANSPARENCY = ':root[data-transparency="reduced"]';

/** The properties declared directly in one block of the shared set, by name. */
function block(selector: string): Map<string, string> {
  const inBlock = sheet.filter(
    (declaration: Declaration) =>
      declaration.blocks.length === 1 && declaration.blocks[0] === selector,
  );
  const names = inBlock.map((declaration) => declaration.property);
  expect(new Set(names).size, `a property declared twice in ${selector}`).toBe(
    names.length,
  );
  return new Map(inBlock.map((d) => [d.property, d.value]));
}

/** "iris-soft (on base)" in the palette is --e6-iris-soft-on-base in the app. */
const roleProperty = (role: string) =>
  `--e6-${role.replace(/ \(on (\w+)\)$/, "-on-$1")}`;

// Design §5.3, "Glass values" and "Layers". Border: white at 7% in dark, ink (#18191f) at 9% in light. Light shadow:
// violet-grey #28285A at 12% (the Manager, 2026-12-04).
const GLASS = {
  dark: {
    "--e6-glass-panel-top": "rgba(35, 36, 44, 0.72)",
    "--e6-glass-panel-bottom": "rgba(27, 28, 34, 0.66)",
    "--e6-glass-border": "rgba(255, 255, 255, 0.07)",
    "--e6-glass-highlight": "rgba(255, 255, 255, 0.06)",
    "--e6-glass-shadow": "0 20px 50px rgba(0, 0, 0, 0.35)",
    "--e6-glow-opacity": "0.55",
  },
  light: {
    "--e6-glass-panel-top": "rgba(255, 255, 255, 0.84)",
    "--e6-glass-panel-bottom": "rgba(250, 250, 253, 0.76)",
    "--e6-glass-border": "rgba(24, 25, 31, 0.09)",
    "--e6-glass-highlight": "rgba(255, 255, 255, 0.95)",
    "--e6-glass-shadow": "0 18px 40px rgba(40, 40, 90, 0.12)",
    "--e6-glow-opacity": "0.35",
  },
};

describe("the shared set of values", () => {
  it.each(APPEARANCES)(
    "has every colour role of the %s theme, with the palette's value",
    (appearance) => {
      const values = block(appearanceBlock(appearance));
      const roles = Object.entries(palette.themes[appearance].colours);
      expect(roles).toHaveLength(31);
      for (const [role, { hex }] of roles) {
        expect(values.get(roleProperty(role)), role).toBe(hex.toLowerCase());
      }
    },
  );

  it("has the fill and deep of each of the 8 repository colours, the same in both themes", () => {
    const values = block(":root");
    const colours = palette.repository_colours.colours;
    expect(colours).toHaveLength(8);
    for (const { name, fill, deep } of colours) {
      const property = `--e6-repository-${name.toLowerCase()}`;
      expect(values.get(`${property}-fill`), name).toBe(fill.toLowerCase());
      expect(values.get(`${property}-deep`), name).toBe(deep.toLowerCase());
    }
  });

  it.each(APPEARANCES)(
    "has the glass values and the glow's opacity of §5.3 in the %s theme",
    (appearance) => {
      const values = block(appearanceBlock(appearance));
      for (const [property, value] of Object.entries(GLASS[appearance])) {
        expect(values.get(property), property).toBe(value);
      }
    },
  );

  it.each(APPEARANCES)(
    "holds nothing else in the %s theme but its colour scheme",
    (appearance) => {
      const expected = [
        "color-scheme",
        ...Object.keys(palette.themes[appearance].colours).map(roleProperty),
        ...Object.keys(GLASS[appearance]),
        ...palette.repository_colours.colours.map(
          ({ name }) => `--e6-repository-${name.toLowerCase()}-card-shadow`,
        ),
      ];
      const values = block(appearanceBlock(appearance));
      expect([...values.keys()].sort()).toEqual(expected.sort());
      expect(values.get("color-scheme")).toBe(appearance);
    },
  );

  it("has the blurs, radii, fonts and type sizes of §5.3, named after their use", () => {
    const values = block(":root");
    expect(Object.fromEntries(values)).toMatchObject({
      "--e6-glass-blur": "28px",
      "--e6-glow-blur": "90px",
      "--e6-radius-card": "18px",
      "--e6-radius-dispatch-form": "22px",
      "--e6-radius-bar": "16px",
      "--e6-radius-dock-item": "14px",
      "--e6-radius-option-card": "14px",
      "--e6-radius-field": "12px",
      "--e6-radius-popover": "12px",
      "--e6-radius-code-well": "12px",
      "--e6-radius-button": "10px",
      "--e6-radius-theme-tile": "10px",
      "--e6-radius-small-button": "8px",
      "--e6-radius-keycap": "6px",
      "--e6-radius-pill": "9999px",
      "--e6-font-text": "system-ui",
      "--e6-font-code": "ui-monospace",
      "--e6-type-first-run-title-size": "34px",
      "--e6-type-first-run-title-weight": "780",
      "--e6-type-space-title-size": "28px",
      "--e6-type-space-title-weight": "750",
      "--e6-type-space-title-tracking": "-0.025em",
      "--e6-type-hero-title-size": "21px",
      "--e6-type-hero-title-weight": "720",
      "--e6-type-form-title-size": "19px",
      "--e6-type-form-title-weight": "750",
      "--e6-type-card-title-size": "15px",
      "--e6-type-card-title-weight": "700",
      "--e6-type-field-size": "14px",
      "--e6-type-body-size": "13px",
      "--e6-type-body-line-height": "1.45",
      "--e6-type-row-size": "12.5px",
      "--e6-type-meta-size": "12px",
      "--e6-type-eyebrow-size": "11px",
      "--e6-type-eyebrow-weight": "650",
      "--e6-type-eyebrow-tracking": "0.04em",
    });
  });

  it("has the dock foot's type, which the design leaves open: the body size at the dock names' weight", () => {
    // Proposed in docs/decisions/0003-shell.md: §6 gives the dock's names 650, and §5.3 gives body text 13 px.
    expect(Object.fromEntries(block(":root"))).toMatchObject({
      "--e6-type-dock-foot-size": "13px",
      "--e6-type-dock-foot-weight": "650",
    });
  });

  it("has the repository glyph's white letter, its top highlight white at 25%, and each colour's shadow, its fill at 33%", () => {
    // Design §6, Repository glyph. 33% of 255 is 84, 0x54 in an 8-digit hex colour.
    const values = Object.fromEntries(block(":root"));
    expect(values).toMatchObject({
      "--e6-repository-letter": "#ffffff",
      "--e6-repository-glyph-highlight": "rgba(255, 255, 255, 0.25)",
    });
    for (const { name, fill } of palette.repository_colours.colours) {
      expect(values[`--e6-repository-${name.toLowerCase()}-shadow`], name).toBe(
        `${fill.toLowerCase()}54`,
      );
    }
  });

  it("has each colour's dock card border, its fill at 33%, which is the glyph's shadow colour", () => {
    // Design §5.2: the open repository's dock card has its border at 33%, as §6 gives the glyph's shadow. One value
    // serves both, so the two can't drift apart.
    const values = Object.fromEntries(block(":root"));
    for (const { name } of palette.repository_colours.colours) {
      const property = `--e6-repository-${name.toLowerCase()}`;
      expect(values[`${property}-card-border`], name).toBe(
        `var(${property}-shadow)`,
      );
    }
  });

  // Design §5.2: the dock card's shadow is the repository's fill at 20% in dark and 13% in light, 0x33 and 0x21 in an
  // 8-digit hex colour. Its offset and blur are the glass shadow's in the same theme (decision 0007).
  const CARD_SHADOW = {
    dark: { offsetAndBlur: "0 20px 50px", alpha: "33" },
    light: { offsetAndBlur: "0 18px 40px", alpha: "21" },
  };

  it.each(APPEARANCES)(
    "has each colour's dock card shadow in the %s theme",
    (appearance) => {
      const values = block(appearanceBlock(appearance));
      const { offsetAndBlur, alpha } = CARD_SHADOW[appearance];
      expect(GLASS[appearance]["--e6-glass-shadow"]).toMatch(
        new RegExp(`^${offsetAndBlur} `),
      );
      for (const { name, fill } of palette.repository_colours.colours) {
        expect(
          values.get(`--e6-repository-${name.toLowerCase()}-card-shadow`),
          name,
        ).toBe(`${offsetAndBlur} ${fill.toLowerCase()}${alpha}`);
      }
    },
  );

  it("has the primary button's Iris shadow, the same in both themes: Iris at 33%, as the glyph's (decision 0004)", () => {
    const iris = APPEARANCES.map((appearance) =>
      palette.themes[appearance].colours.iris?.hex.toLowerCase(),
    );
    expect(new Set(iris).size).toBe(1);
    expect(Object.fromEntries(block(":root"))).toMatchObject({
      "--e6-button-primary-shadow": `0 4px 14px ${iris[0]}54`,
    });
  });

  it("has the keycap's fill inside a primary button, white at 18% in both themes (§6 Keycap)", () => {
    expect(Object.fromEntries(block(":root"))).toMatchObject({
      "--e6-keycap-on-primary": "rgba(255, 255, 255, 0.18)",
    });
  });

  it("makes every glass value a solid surface colour and hides the glow under Reduce Transparency", () => {
    // BD-002 "Reduce Transparency", with the Manager's answer of 2026-12-04: the panel's top, bottom and highlight
    // become bg-surface, the border border-subtle, and there is no shadow, backdrop blur or glow.
    expect(Object.fromEntries(block(REDUCED_TRANSPARENCY))).toEqual({
      "--e6-glass-panel-top": "var(--e6-bg-surface)",
      "--e6-glass-panel-bottom": "var(--e6-bg-surface)",
      "--e6-glass-highlight": "var(--e6-bg-surface)",
      "--e6-glass-border": "var(--e6-border-subtle)",
      "--e6-glass-shadow": "none",
      "--e6-glass-blur": "0px",
      "--e6-glow-opacity": "0",
    });
  });

  it("puts Reduce Transparency's block after both appearances, so its values win over theirs", () => {
    const firstIn = (selector: string) =>
      sheet.findIndex((declaration) => declaration.blocks[0] === selector);
    const reduced = firstIn(REDUCED_TRANSPARENCY);
    expect(reduced).toBeGreaterThan(-1);
    for (const appearance of APPEARANCES) {
      const lastOfAppearance = sheet.findLastIndex(
        (declaration) => declaration.blocks[0] === appearanceBlock(appearance),
      );
      expect(reduced, appearance).toBeGreaterThan(lastOfAppearance);
    }
  });

  it("puts every value in one of its four blocks, outside any other rule", () => {
    const allowed = [
      ":root",
      appearanceBlock("dark"),
      appearanceBlock("light"),
      REDUCED_TRANSPARENCY,
    ];
    for (const declaration of sheet) {
      expect(declaration.blocks, declaration.property).toHaveLength(1);
      expect(allowed, declaration.property).toContain(declaration.blocks[0]);
    }
  });
});
