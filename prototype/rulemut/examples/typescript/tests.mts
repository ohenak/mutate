import assert from "node:assert/strict";
import {refund} from "./refund.mts";
assert.equal(refund(10000, 0, 10000), 10000);
