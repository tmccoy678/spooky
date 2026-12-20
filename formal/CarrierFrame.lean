import Mathlib

namespace CarrierFrame

/-- A frame-free carrier for two values: their sum and unsigned gap. -/
def pairCarrier {K : Type*} [AddCommGroup K] [LinearOrder K] [IsOrderedAddMonoid K]
    (a b : K) : K × K :=
  (a + b, |a - b|)

/-- The one-bit frame selecting which member of the unordered pair comes first. -/
def pairFrame {K : Type*} [LinearOrder K] [DecidableLE K]
    (a b : K) : Bool :=
  decide (b ≤ a)

/-- Decode an ordered pair from a sum, unsigned gap, and one frame bit. -/
def decodePair {K : Type*} [Field K] [LinearOrder K] [IsStrictOrderedRing K]
    (sum gap : K) (forward : Bool) : K × K :=
  if forward then
    ((sum + gap) / 2, (sum - gap) / 2)
  else
    ((sum - gap) / 2, (sum + gap) / 2)

/--
The frame-free `(sum, |gap|)` carrier preserves the complete unordered pair,
and the single comparison bit restores its ordered placement exactly.
-/
theorem decode_pairCarrier {K : Type*} [Field K] [LinearOrder K] [IsStrictOrderedRing K]
    (a b : K) :
    decodePair (pairCarrier a b).1 (pairCarrier a b).2 (pairFrame a b) = (a, b) := by
  by_cases h : b ≤ a
  · simp [decodePair, pairCarrier, pairFrame, h, abs_of_nonneg (sub_nonneg.mpr h)]
  · have hab : a ≤ b := le_of_not_ge h
    simp [decodePair, pairCarrier, pairFrame, h, abs_of_nonpos (sub_nonpos.mpr hab)]
    constructor <;> ring

/-- Forgetting the frame makes the carrier invariant under swapping the pair. -/
theorem pairCarrier_swap {K : Type*} [AddCommGroup K] [LinearOrder K]
    [IsOrderedAddMonoid K]
    (a b : K) :
    pairCarrier a b = pairCarrier b a := by
  simp [pairCarrier, add_comm, abs_sub_comm]

end CarrierFrame
