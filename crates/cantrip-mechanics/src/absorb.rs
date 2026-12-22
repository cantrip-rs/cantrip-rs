//! Absorb (CR 702.64), a static ability: "Absorb N" means "If a source would deal damage to this creature, prevent N of
//! that damage." The creature has it as any ability it was given, and can lose it; the prevention is the core's
//! (`AbilityDef::Absorb`), one for each instance the damaged creature has. Lymph Sliver gives it to Slivers.

use cantrip_api::*;

/// "Absorb N" (CR 702.64a), in the `delayed` of the card that gives it; `text` is the ability's full text, which is also what a player
/// who orders several effects on the damage is shown (CR 616.1).
pub const fn absorb(n: u32, text: &'static str) -> AbilityDef {
    AbilityDef::Absorb(AbsorbDef { n, text })
}
