// Magic-byte file type detection shared by upload routes. The detected type
// must match the claimed extension family; header/extension spoofing fails.
function detectMagicBytes(buffer) {
  if (!buffer || buffer.length < 12) return null;
  if (buffer[0] === 0xFF && buffer[1] === 0xD8 && buffer[2] === 0xFF) return 'image/jpeg';
  if (
    buffer[0] === 0x89 && buffer[1] === 0x50 && buffer[2] === 0x4E && buffer[3] === 0x47 &&
    buffer[4] === 0x0D && buffer[5] === 0x0A && buffer[6] === 0x1A && buffer[7] === 0x0A
  ) return 'image/png';
  if (
    buffer[0] === 0x52 && buffer[1] === 0x49 && buffer[2] === 0x46 && buffer[3] === 0x46 &&
    buffer[8] === 0x57 && buffer[9] === 0x45 && buffer[10] === 0x42 && buffer[11] === 0x50
  ) return 'image/webp';
  if (buffer[0] === 0x1A && buffer[1] === 0x45 && buffer[2] === 0xDF && buffer[3] === 0xA3) return 'video/webm';
  if (buffer[4] === 0x66 && buffer[5] === 0x74 && buffer[6] === 0x79 && buffer[7] === 0x70) {
    const brand = buffer.subarray(8, 12).toString('ascii');
    return brand.toLowerCase().startsWith('qt') ? 'video/quicktime' : 'video/mp4';
  }
  return null;
}

function extensionMatchesDetectedType(ext, detectedMime) {
  const imageExts = ['.jpg', '.jpeg', '.png', '.webp'];
  const videoExts = ['.mp4', '.mov', '.webm'];
  if (imageExts.includes(ext)) {
    if (ext === '.jpg' || ext === '.jpeg') return detectedMime === 'image/jpeg';
    if (ext === '.png') return detectedMime === 'image/png';
    if (ext === '.webp') return detectedMime === 'image/webp';
  }
  if (videoExts.includes(ext)) {
    if (ext === '.webm') return detectedMime === 'video/webm';
    if (ext === '.mp4' || ext === '.mov') return detectedMime === 'video/mp4' || detectedMime === 'video/quicktime';
  }
  return false;
}

module.exports = { detectMagicBytes, extensionMatchesDetectedType };
