/**
 * Why the checkout is not free, one sentence each, or an empty list when it is.
 */
export type ReadCheckoutState = () => Promise<string[]>;
