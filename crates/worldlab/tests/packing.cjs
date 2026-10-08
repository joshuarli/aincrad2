const assert = require('node:assert/strict');
const { gzipSync } = require('node:zlib');
const { decodeReportBase64, decodeReportChunk } = require('../src/report/packing.js');

async function main() {
    for (const source of ['', '<template>雪 💥 é & </script> ~0~~</template>', 'Kept source'.repeat(100)]) {
        const gzip = gzipSync(Buffer.from(source), { mtime: 0 });
        assert.equal(await decodeReportChunk(gzip.toString('base64')), source);
    }
    const everyByte = Buffer.from(Array.from({ length: 256 }, (_, index) => index));
    assert.deepEqual(Buffer.from(decodeReportBase64(everyByte.toString('base64'))), everyByte);
    for (const source of ['A', 'AAA', 'A===', 'Zg=Z', 'Zh==', 'Zm9=', 'Zg==AAAA', 'Zg==\n', 'Zm 9v', '💥', null]) {
        assert.throws(() => decodeReportBase64(source), /packed report base64/);
    }
    const valid = gzipSync(Buffer.from('<template>Kept source</template>'), { mtime: 0 });
    const corrupt = Buffer.from(valid);
    corrupt[corrupt.length - 8] ^= 1;
    await assert.rejects(() => decodeReportChunk(corrupt.toString('base64')));
    for (const length of [0, 1, 9, valid.length - 1]) {
        await assert.rejects(() => decodeReportChunk(valid.subarray(0, length).toString('base64')));
    }
    for (const tail of [Buffer.from([1]), gzipSync(Buffer.from('Another member'))]) {
        await assert.rejects(() => decodeReportChunk(Buffer.concat([valid, tail]).toString('base64')));
    }
    await assert.rejects(() => decodeReportChunk(gzipSync(Buffer.from([255, 254])).toString('base64')));
    console.log('Gzip report decoder preserves UTF-8 text and rejects malformed data.');
}
main().catch(error => { console.error(error); process.exitCode = 1; });
