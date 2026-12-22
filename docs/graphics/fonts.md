# Font & Text Rendering Engine (Milestone D)

PYRON uses **`ab_glyph`** inside `native/rust/crates/pyron-font` for:
- Real TTF/OTF font loading (`PyronFont::from_file` / `from_bytes`).
- UTF-8 / Unicode text measurement with kerning and line height.
- Grayscale coverage glyph rasterization.
- Shelf-packed dynamic `FontAtlas` with glyph caching.
