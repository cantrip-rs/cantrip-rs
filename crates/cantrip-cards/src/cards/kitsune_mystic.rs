use cantrip_api::*;
use cantrip_mechanics::{attach, effects, triggers};
use cantrip_oracle as oracle;

/// "If this creature is enchanted by two or more Auras" (CR 303.4b): counted on the battlefield, whoever controls each Aura.
fn enchanted_by_two_or_more_auras(q: &dyn Query, asker: &Asker) -> bool {
    let aura = q.words(asker.source).subtype(Subtype::Aura);
    q.state().battlefield().iter()
        .filter(|&&id| q.attached_to(id) == Some(asker.source) && q.chars(id).has_subtype(aura))
        .count() >= 2
}

/// Autumn-Tail, Kitsune Sage, the flipped half (CR 710.1b).
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), attach::attach_target_aura_to_another_creature,
        "{1}: Attach target Aura attached to a creature to another creature.")
        .targets(&[attach::AURA_ATTACHED_TO_A_CREATURE])],
    ..oracle::AUTUMN_TAIL_KITSUNE_SAGE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_END_STEP, effects::flip_self,
        "At the beginning of the end step, if this creature is enchanted by two or more Auras, flip it.")
        .condition(enchanted_by_two_or_more_auras)],
    flip: Some(&FLIPPED),
    ..oracle::KITSUNE_MYSTIC
};
