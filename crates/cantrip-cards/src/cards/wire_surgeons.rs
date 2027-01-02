use cantrip_api::*;
use cantrip_mechanics::{encore, its_mana_cost, statics};
use cantrip_oracle as oracle;

/// "Each artifact creature card in your graveyard" (CR 108.2b, 613.1f): the cards, not tokens, in its controller's graveyard that
/// are both artifacts and creatures as the earlier layers left them.
fn artifact_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let card = q.state().obj(affected);
    let yours = card.zone == Zone::graveyard(q.controller(source)) && !card.token && !card.card_copy;
    yours && so_far.is(CardType::Creature) && so_far.is(CardType::Artifact)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        artifact_creature_cards_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each artifact creature card in your graveyard has encore. Its encore cost is equal to its mana cost.",
    )
    .everywhere()],
    // The ability it gives, second: encore costing the mana cost of the card that has it (CR 702.141a, 118.6). The first is the
    // sacrifice encore's own delayed ability makes.
    delayed: &[
        encore::SACRIFICE,
        encore::ability(
            ManaCost::ZERO,
            "Encore (Exile this card from your graveyard and pay its mana cost: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        )
        .cost_change(its_mana_cost::change)
        .condition(its_mana_cost::payable),
    ],
    ..oracle::WIRE_SURGEONS
};
