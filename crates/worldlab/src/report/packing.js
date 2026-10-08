// Packed data contains only inert template markup. Restore its original locations before
// the report expands fragments or reads sheets; text is never evaluated as JavaScript.
const REPORT_BASE64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

function decodeReportBase64(source) {
    if (typeof source !== 'string' || !/^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/.test(source)) throw new Error('invalid packed report base64');
    if (source.endsWith('==') && (REPORT_BASE64.indexOf(source.at(-3)) & 15) !== 0) throw new Error('noncanonical packed report base64');
    if (source.endsWith('=') && !source.endsWith('==') && (REPORT_BASE64.indexOf(source.at(-2)) & 3) !== 0) throw new Error('noncanonical packed report base64');
    const decoded = atob(source);
    const bytes = new Uint8Array(decoded.length);
    for (let index = 0; index < decoded.length; index++) bytes[index] = decoded.charCodeAt(index);
    return bytes;
}

async function decodeReportChunk(source) {
    const bytes = decodeReportBase64(source);
    const expanded = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
    const decoded = await new Response(expanded).arrayBuffer();
    return new TextDecoder('utf-8', { fatal: true }).decode(decoded);
}

async function expandPackedReport() {
    const regions = Array.from(document.querySelectorAll('script[data-report-packed]'));
    if (regions.length === 0) return;
    const payload = JSON.parse(regions[0].textContent);
    if (!payload || typeof payload !== 'object' || Object.keys(payload).sort().join(',') !== 'chunks,version' || payload.version !== 1 || !Array.isArray(payload.chunks) || payload.chunks.length !== regions.length) throw new Error('invalid packed report payload');
    for (const [index, region] of regions.entries()) {
        if (region.dataset.reportPacked !== String(index) || (index !== 0 && region.textContent !== '')) throw new Error('invalid packed report location');
    }
    const restored = await Promise.all(payload.chunks.map(decodeReportChunk));
    for (const [index, region] of regions.entries()) {
        const holder = document.createElement('template');
        holder.innerHTML = restored[index];
        region.replaceWith(holder.content);
    }
}

if (typeof module !== 'undefined') module.exports = { decodeReportBase64, decodeReportChunk };
