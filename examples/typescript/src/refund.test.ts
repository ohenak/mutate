import {test, expect} from "vitest";
import {refund} from "./refund";
test("full balance", () => expect(refund(10000,0,10000)).toBe(10000));
