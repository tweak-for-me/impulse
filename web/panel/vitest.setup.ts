// jsdom measures nothing: reka's slider and popper only need the observer to exist.
globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

// Nor does it match media: the phone's layout.
globalThis.matchMedia ??= (media: string) =>
    ({
        matches: false,
        media,
        addEventListener() {},
        removeEventListener() {},
    }) as unknown as MediaQueryList;
