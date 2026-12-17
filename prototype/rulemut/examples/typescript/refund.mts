export function refund(captured: number, prior: number, requested: number): number {
    const remaining = captured - prior;
    if (requested > remaining) throw new RangeError("limit");
    return requested;
}
