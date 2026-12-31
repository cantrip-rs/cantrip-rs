use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If this card is in your graveyard with a creature card directly above it" (CR 603.4, 404.2): the card put there next after
/// this one (graveyards are ordered oldest first) is a creature card. Asked at upkeep and again as the ability resolves.
fn a_creature_card_directly_above(q: &dyn Query, asker: &Asker) -> bool {
    let cards = q.state().zone(Zone::graveyard(asker.controller));
    let above = cards.iter().position(|&card| card == asker.source).and_then(|at| cards.get(at + 1));
    above.is_some_and(|&card| q.chars(card).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{1}")),
        "At the beginning of your upkeep, if this card is in your graveyard with a creature card directly above it, you may pay {1}. If you do, return this card to your hand.",
    )
    .condition(a_creature_card_directly_above)
    // It is about this card in the graveyard, and works only from there (CR 113.6b, 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    reads_graveyard_order: true,
    ..oracle::DEATH_SPARK
};
