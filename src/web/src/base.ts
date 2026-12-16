// The server redirects a bare mount to its canonical directory URL.
const directory =
  typeof document === "undefined"
    ? "/"
    : new URL(".", document.baseURI).pathname;

export function appPath(path: string) {
  return directory + path.slice(1);
}

export function storageKey(key: string) {
  return directory === "/" ? key : "receipt-master:" + directory + ":" + key;
}
