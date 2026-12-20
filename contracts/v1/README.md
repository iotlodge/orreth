# contracts/v1 — the Ontology of Intention on the wire

<!-- PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0, canon 0012 §3a (JB's lock, decision 2: "a new contracts/v1; v0 frozen as the 0.2 line") · 2026-12-20 -->

`contracts/v0` is frozen: it is what a 0.2 kernel speaks. `contracts/v1` is what a 0.3
kernel speaks. Cells around the world will not all upgrade on one day, so a cell must be
able to say which contract it speaks.

**v1 fixes only the spine** — ids, parents, origin, signatures, associations — and carries
everything else as attributes from a registry that grows without a new version (JB:
*"as long as we have the Intention through act data structures and associations figured
out, we can expand these dataclasses as needed"*).

| File | What it fixes | Built |
|---|---|---|
| `common.schema.json` | `Cell` · `GlobalId` (an id says the cell that minted it) · `CounterRef` · `DID` · `ContentHash` · `ScopePath` · `KernelSig` · the `Spine` every row carries (`scope` · `root` · `origin`) | ids: A0 |
| `identity.schema.json` | `Identity` (a self, born of an approval) · `Device` (a person's passkey) · `DeviceKey` | devices: A0 · identities: A1 |
| `approval.schema.json` | the `Statement` a device signs · the `Approval` record · its proof (`passkey` · `code` · `click` · `policy`) | A0 · policy: A2 |
| `ontology.schema.json` | `Intention` · `Objective` · `Observation` · `Act` · `Evidence` · `Association` | A2–A3 |
| `attributes.schema.json` | the attribute registry; the word lists for criticality and classification | **proposed** — see below |

## Rules

- Same conventions as v0: JSON Schema draft 2020-12, `$id` under
  `https://orreth.ai/contracts/v1/`, nothing needs to be live at those addresses.
- **Semver discipline begins here** (v0's README promised it): a field is never removed
  or re-meant inside v1; a new attribute is a registry entry; a change to the spine is v2.
- The laws these shapes obey are held by fixtures both kernels pass unchanged:
  `spine/conformance/ids-v0.json` (the id law) and `spine/conformance/passkey-v0.json`
  (a device is registered, a device signs, the approval's statement and challenge, any
  cell re-checks a yes). `spine/tests/test_contracts_v1.py` holds the two together: the
  fixtures' good values fit these schemas and their refused values do not.

## Open — JB's word owed

The closed word lists in `attributes.schema.json` are Fable's proposal and no kernel code
enforces them yet: **criticality** `low · medium · high · critical` and **classification**
`public · internal · confidential · restricted` (canon 0012 §4.3).
