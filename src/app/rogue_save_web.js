miniquad_add_plugin({
    name: 'battleblocks_rogue_save',
    version: 1,
    register_plugin(imports) {
        const keys = ['battleblocks.rogue.v1', 'battleblocks.rogue.heat'];
        const encoder = new TextEncoder();
        const decoder = new TextDecoder();

        imports.env.bb_rogue_reduced_motion = () => Number(window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches ?? false);
        imports.env.bb_rogue_save_read = (key, ptr, capacity) => {
            try {
                const text = window.localStorage.getItem(keys[key]);
                if (text === null) return 0;

                const bytes = encoder.encode(text);
                if (ptr !== 0 && bytes.length <= capacity) {
                    new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
                }
                return bytes.length;
            } catch {
                return 0;
            }
        };

        imports.env.bb_rogue_save_write = (key, ptr, len) => {
            try {
                if (ptr === 0) {
                    window.localStorage.removeItem(keys[key]);
                } else {
                    const bytes = new Uint8Array(wasm_memory.buffer, ptr, len);
                    window.localStorage.setItem(keys[key], decoder.decode(bytes));
                }
            } catch {
                // A browser can block storage or run out of quota.
            }
        };
    },
});
