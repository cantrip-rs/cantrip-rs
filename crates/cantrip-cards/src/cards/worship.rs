use cantrip_api::*;
use cantrip_mechanics::replacements::{damage_would_reduce_your_life_below, reduces_your_life_to};
use cantrip_oracle as oracle;

/// "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead." (CR 614.1a,
/// 120.3a): the life loss of damage that would take you below 1 is replaced while you control a creature permanent (CR
/// 109.2). The rule is the one Ali from Cairo follows, with that condition added (`damage_would_reduce_your_life_below`).
fn damage_below_1_while_you_control_a_creature(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    damage_would_reduce_your_life_below::<1>(q, asker, proposal)
        && q.permanents_of(asker.controller).into_iter().any(|p| q.chars(p).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        damage_below_1_while_you_control_a_creature,
        reduces_your_life_to::<1>,
        "damage reduces your life total to 1 instead",
    )],
    ..oracle::WORSHIP
};
