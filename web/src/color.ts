const HEX_COLOR = /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i;
const RGB_FUNCTION = /^rgba?\(([^()]*)\)$/i;
const CHANNEL = /^(\d*\.?\d+)(%?)$/;

/**
 * Returns an opaque form of a CSS colour that three.js `Color` parses without warnings.
 *
 * Production CSS minifies `rgba(...)` tokens to eight-digit hex, which `Color` rejects, so alpha
 * is dropped from four- and eight-digit hex and from `rgb()`/`rgba()` in comma or space/slash
 * syntax. Other values (three- and six-digit hex, named colours, `hsl()`) pass through unchanged.
 */
export function opaqueCssColor(value: string): string {
  const text = value.trim();
  const hex = HEX_COLOR.exec(text);
  if (hex) {
    const digits = hex[1];
    return digits.length === 4 || digits.length === 8 ? `#${digits.slice(0, (digits.length * 3) / 4)}` : text;
  }
  const rgb = RGB_FUNCTION.exec(text);
  const channels = rgb ? rgbChannels(rgb[1]) : null;
  return channels ? `#${channels.map((channel) => channel.toString(16).padStart(2, '0')).join('')}` : text;
}

function rgbChannels(components: string): number[] | null {
  // Comma syntax is `r, g, b[, a]`; space syntax is `r g b[ / a]`.
  const legacy = components.includes(',');
  const [color, ...alpha] = legacy ? [components] : components.split('/');
  const parts = legacy ? color.split(',') : color.trim().split(/\s+/);
  if (alpha.length > 1 || parts.length < 3 || parts.length > (legacy ? 4 : 3)) return null;
  const channels = parts.slice(0, 3).map(channelByte);
  return channels.includes(null) ? null : (channels as number[]);
}

/** A number or percentage channel as a byte clamped to 255; null when it is neither. */
function channelByte(part: string): number | null {
  const match = CHANNEL.exec(part.trim());
  if (!match) return null;
  return Math.round(Math.min(255, (Number(match[1]) * (match[2] ? 255 : 100)) / 100));
}
