use cantrip_api::*;
use cantrip_mechanics::{its_mana_cost, scavenge, statics};
use cantrip_oracle as oracle;

/// "Each creature card in your graveyard" (CR 108.2b, 613.1f): the cards, not tokens, in its controller's graveyard that are
/// creature cards as the earlier layers left them.
fn creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    let card = state.obj(affected);
    card.zone == Zone::graveyard(q.controller(source)) && !card.token && !card.card_copy && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        creature_cards_in_your_graveyard,
        statics::grant_delayed_ability,
        "Each creature card in your graveyard has scavenge. The scavenge cost is equal to its mana cost.",
    )
    .everywhere()],
    // The ability it gives: scavenge costing the mana cost of the card that has it (CR 702.97a, 118.7).
    delayed: &[scavenge::ability(
        ManaCost::ZERO,
        "Scavenge (Exile this card from your graveyard and pay its mana cost: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
    )
    .cost_change(its_mana_cost::change)
    .condition(its_mana_cost::payable)],
    ..oracle::YOUNG_DEATHCLAWS
};
