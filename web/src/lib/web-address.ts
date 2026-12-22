/** What the API takes as an address (`WebAddress`, api/openapi/component/web_address.yaml). */
export const WEB_ADDRESS = { max: 2048 } as const;

/** `http` or `https` and nothing else: never a `javascript:` to put in a link. */
export function isWebAddress(value: string): boolean {
  return /^https?:\/\//i.test(value) && URL.canParse(value);
}
