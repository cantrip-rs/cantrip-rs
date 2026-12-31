use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target tapped creature you control" (CR 115.1, 109.5): attacking or not (the ruling).
fn another_tapped_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_you_control_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).tapped)
}

/// "If a nontoken creature an opponent owns would die or a creature card not on the battlefield would be put into an opponent's
/// graveyard" (CR 614.1a, 404.2): either way a card on its way to an opponent's graveyard, which is a creature where it is moving
/// from (the ruling): a land that is a creature as it dies, and no bestowed Aura.
fn creature_card_to_an_opponents_graveyard(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::card_to_an_opponents_graveyard(q, asker, proposal)
        && matches!(proposal, Proposal::ZoneChange(z) if q.chars(z.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::plus_one_counters_on_target::<1>,
        "Whenever Anafenza attacks, put a +1/+1 counter on another target tapped creature you control.",
    )
    .targets(&[target(another_tapped_creature_you_control)])],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        creature_card_to_an_opponents_graveyard,
        replacements::exile_instead_apply,
        "exiles a creature card an opponent's graveyard would receive",
    )],
    ..oracle::ANAFENZA_THE_FOREMOST
};
