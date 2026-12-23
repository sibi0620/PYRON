"""Predefined RGBA color constants and simple color helpers for PYRON."""

ColorTuple = tuple[int, int, int, int]
ColorFloat = tuple[float, float, float, float]

# --- Neutrals ---
WHITE: ColorTuple = (255, 255, 255, 255)
OFF_WHITE: ColorTuple = (245, 245, 240, 255)
LIGHT_GRAY: ColorTuple = (200, 200, 200, 255)
SILVER: ColorTuple = (192, 192, 192, 255)
GRAY: ColorTuple = (130, 130, 130, 255)
SLATE: ColorTuple = (96, 108, 128, 255)
DARK_GRAY: ColorTuple = (40, 40, 44, 255)
CHARCOAL: ColorTuple = (24, 26, 32, 255)
BLACK: ColorTuple = (0, 0, 0, 255)
TRANSPARENT: ColorTuple = (0, 0, 0, 0)

# --- Reds & Pinks ---
LIGHT_RED: ColorTuple = (255, 112, 112, 255)
RED: ColorTuple = (230, 41, 55, 255)
CRIMSON: ColorTuple = (220, 20, 60, 255)
DARK_RED: ColorTuple = (148, 24, 34, 255)
MAROON: ColorTuple = (128, 0, 0, 255)
PINK: ColorTuple = (255, 109, 194, 255)
HOT_PINK: ColorTuple = (255, 64, 152, 255)
CORAL: ColorTuple = (255, 127, 80, 255)
SALMON: ColorTuple = (250, 128, 114, 255)

# --- Oranges & Yellows ---
ORANGE: ColorTuple = (255, 161, 0, 255)
DARK_ORANGE: ColorTuple = (220, 110, 0, 255)
AMBER: ColorTuple = (255, 191, 0, 255)
GOLD: ColorTuple = (255, 203, 0, 255)
YELLOW: ColorTuple = (253, 249, 0, 255)
LIGHT_YELLOW: ColorTuple = (255, 255, 153, 255)
CREAM: ColorTuple = (255, 248, 220, 255)
BEIGE: ColorTuple = (211, 176, 131, 255)

# --- Greens ---
LIME: ColorTuple = (0, 158, 47, 255)
LIGHT_GREEN: ColorTuple = (144, 238, 144, 255)
GREEN: ColorTuple = (0, 228, 48, 255)
EMERALD: ColorTuple = (46, 204, 113, 255)
MINT: ColorTuple = (102, 255, 178, 255)
DARK_GREEN: ColorTuple = (0, 117, 44, 255)
FOREST: ColorTuple = (34, 139, 34, 255)
TEAL: ColorTuple = (0, 150, 136, 255)
OLIVE: ColorTuple = (128, 128, 0, 255)

# --- Blues & Cyans ---
CYAN: ColorTuple = (0, 228, 228, 255)
SKY_BLUE: ColorTuple = (102, 191, 255, 255)
LIGHT_BLUE: ColorTuple = (135, 206, 250, 255)
STEEL_BLUE: ColorTuple = (70, 130, 180, 255)
BLUE: ColorTuple = (0, 121, 241, 255)
ROYAL_BLUE: ColorTuple = (65, 105, 225, 255)
DARK_BLUE: ColorTuple = (0, 82, 172, 255)
NAVY: ColorTuple = (18, 32, 68, 255)
MIDNIGHT: ColorTuple = (16, 20, 32, 255)
INDIGO: ColorTuple = (75, 0, 130, 255)

# --- Purples & Magentas ---
MAGENTA: ColorTuple = (255, 0, 255, 255)
LAVENDER: ColorTuple = (200, 162, 255, 255)
VIOLET: ColorTuple = (135, 60, 190, 255)
PURPLE: ColorTuple = (200, 122, 255, 255)
DARK_PURPLE: ColorTuple = (112, 31, 126, 255)
PLUM: ColorTuple = (142, 69, 133, 255)

# --- Browns ---
TAN: ColorTuple = (210, 180, 140, 255)
WOOD: ColorTuple = (158, 107, 66, 255)
BROWN: ColorTuple = (127, 106, 79, 255)
DARK_BROWN: ColorTuple = (76, 63, 47, 255)


def rgb(r: int, g: int, b: int, a: int = 255) -> ColorTuple:
    """Create a clamped 0..255 RGBA color tuple."""
    return (
        max(0, min(255, int(r))),
        max(0, min(255, int(g))),
        max(0, min(255, int(b))),
        max(0, min(255, int(a))),
    )


def hex_color(value: str, alpha: int = 255) -> ColorTuple:
    """Parse a hex color string like ``'#38bdf8'`` or ``'#fff'`` into an RGBA tuple."""
    text = value.strip().lstrip("#")
    if len(text) == 3:
        text = "".join(ch * 2 for ch in text)
    if len(text) == 6:
        r, g, b = int(text[0:2], 16), int(text[2:4], 16), int(text[4:6], 16)
        return (r, g, b, max(0, min(255, int(alpha))))
    if len(text) == 8:
        return (
            int(text[0:2], 16),
            int(text[2:4], 16),
            int(text[4:6], 16),
            int(text[6:8], 16),
        )
    raise ValueError(f"Invalid hex color '{value}' (expected #RGB, #RRGGBB, or #RRGGBBAA)")


def color_float(color: ColorTuple) -> ColorFloat:
    """Convert a 0..255 RGBA color tuple into normalized 0.0..1.0 floats (great for 3D)."""
    return (color[0] / 255.0, color[1] / 255.0, color[2] / 255.0, color[3] / 255.0)


__all__ = [
    "AMBER",
    "BEIGE",
    "BLACK",
    "BLUE",
    "BROWN",
    "CHARCOAL",
    "CORAL",
    "CREAM",
    "CRIMSON",
    "CYAN",
    "DARK_BLUE",
    "DARK_BROWN",
    "DARK_GRAY",
    "DARK_GREEN",
    "DARK_ORANGE",
    "DARK_PURPLE",
    "DARK_RED",
    "EMERALD",
    "FOREST",
    "GOLD",
    "GRAY",
    "GREEN",
    "HOT_PINK",
    "INDIGO",
    "LAVENDER",
    "LIGHT_BLUE",
    "LIGHT_GRAY",
    "LIGHT_GREEN",
    "LIGHT_RED",
    "LIGHT_YELLOW",
    "LIME",
    "MAGENTA",
    "MAROON",
    "MIDNIGHT",
    "MINT",
    "NAVY",
    "OFF_WHITE",
    "OLIVE",
    "ORANGE",
    "PINK",
    "PLUM",
    "PURPLE",
    "RED",
    "ROYAL_BLUE",
    "SALMON",
    "SILVER",
    "SKY_BLUE",
    "SLATE",
    "STEEL_BLUE",
    "TAN",
    "TEAL",
    "TRANSPARENT",
    "VIOLET",
    "WHITE",
    "WOOD",
    "YELLOW",
    "color_float",
    "hex_color",
    "rgb",
]
