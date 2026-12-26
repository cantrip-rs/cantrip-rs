use cantrip_api::*;
use cantrip_mechanics::{effects, targets, transmute::transmute};
use cantrip_oracle as oracle;

/// "Target creature that isn't enchanted" (CR 115.1, 303.4b): a creature on the battlefield with no Aura attached to it.
fn unenchanted_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !targets::is_enchanted(q, id))
}

/// "Destroy target creature that isn't enchanted. It can't be regenerated." (CR 701.8, 701.19c). Transmute {1}{B}{B} (CR 702.53a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(unenchanted_creature)], effects::destroy_first_target_no_regen),
    abilities: &[transmute(
        mana("{1}{B}{B}"),
        "Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::BRAINSPOIL
};
