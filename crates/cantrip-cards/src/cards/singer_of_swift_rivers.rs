use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may cast Merfolk spells as though they had flash" (CR 601.3, 601.3b, 702.8a): its controller's, from whatever zone
/// they cast them from, the spell judged as it would be on the stack under them (CR 601.3e); the Merfolk type is read through
/// the words of this card's text (CR 612).
fn merfolk_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Merfolk))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>, "When this creature enters, put a shield counter on another target creature you control.")
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    flash_rules: &[merfolk_you_cast],
    ..oracle::SINGER_OF_SWIFT_RIVERS
};
