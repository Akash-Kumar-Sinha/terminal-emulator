# Akssora UI Typeface

**Akssora UI** is an original proportional geometric sans-serif typeface engineered specifically for the Akssora terminal emulator and developer workspace.

## Weights & Files
- `static/AkssoraUI-Regular.ttf` (400)
- `static/AkssoraUI-Medium.ttf` (500)
- `static/AkssoraUI-SemiBold.ttf` (600)
- `static/AkssoraUI-Bold.ttf` (700)
- `sources/AkssoraUI-{Regular,Medium,SemiBold,Bold}.json`: Editable vector glyph contour & kerning sources.
- `build_akssora_ui.py`: Zero-dependency TrueType (`.ttf`) compiler generating both JSON sources and binary SFNT/TTF fonts.

## Metrics (`unitsPerEm = 1000`)
- Ascender: `920`, Descender: `-230`, Line Gap: `0`
- Cap Height: `720`, x-Height: `530`

## Character Coverage (189 glyphs)
- **Uppercase**: `A–Z`
- **Lowercase**: `a–z`
- **Numerals**: `0–9` (slashed `0`, serifed `I`, hooked `l`, flagged `1` for small-size disambiguation)
- **Punctuation**: `! " # $ % & ' ( ) * + , - . / : ; < = > ? @ [ \ ] ^ _ \` { | } ~`
- **Currency & Math**: `€ £ ¥ ¢ ₹ ± × ÷ − ≠ ≤ ≥ ≈ ∞ °`
- **Interface & Typography**: `… – — ‘ ’ “ ” • · → ← ↑ ↓ ✓ ✕ ▸ ▾ § © ® ™`
- **Extended Latin-1**: `À–Ý`, `à–ÿ`, `ß`, `Æ`, `æ`, `Ø`, `ø`, `Ç`, `ç`, `Ñ`, `ñ`

## Regenerating Fonts
```bash
python3 assets/fonts/Akssora_UI/build_akssora_ui.py
```

## Rust Integration & Embedding
`FontManager::new_ui(UiFontWeight)` in `crates/akssora-terminal-renderer/src/font.rs` embeds all four `.ttf` weights via `include_bytes!`, falls back gracefully to system sans-serif/monospace fonts if invalid, and `GlyphAtlas` keys cached glyphs by `(char, bold, italic, size_bits, font_id)` so UI and terminal monospace fonts share the `R8Unorm` atlas without collisions.

## License
MIT License (Copyright (c) 2026 Akssora).
