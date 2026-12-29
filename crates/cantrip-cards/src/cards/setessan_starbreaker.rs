use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Aura" (CR 115.1, 303.4): an Aura on the battlefield, whoever controls it and whatever it is attached to. The subtype is read
/// through the words of the ability's source (CR 612.1).
fn aura(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ENCHANTMENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Aura)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_destroy_first_target, "When this creature enters, you may destroy target Aura.")
        .targets(&[target(aura)])],
    ..oracle::SETESSAN_STARBREAKER
};
