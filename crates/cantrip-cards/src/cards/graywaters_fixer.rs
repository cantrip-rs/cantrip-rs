use cantrip_api::*;
use cantrip_mechanics::{encore, outlaw, statics};
use cantrip_oracle as oracle;

/// "Each outlaw creature card in your graveyard" (CR 108.2b, 613.1f, 700.12): the cards, not tokens, in its controller's graveyard
/// that are creature cards and Assassins, Mercenaries, Pirates, Rogues or Warlocks as the earlier layers left them.
fn outlaw_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let card = q.state().obj(affected);
    card.zone == Zone::graveyard(q.controller(source)) && !card.token && !card.card_copy && so_far.is(CardType::Creature) && outlaw::is_outlaw(so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        outlaw_creature_cards_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each outlaw creature card in your graveyard has encore {X}, where X is its mana value.",
    )
    .everywhere()],
    // The ability it gives is 1; X is the mana value of the card that has it, in the graveyard (CR 107.3i, 202.3).
    delayed: &[
        encore::SACRIFICE,
        encore::ability(
            mana("{X}"),
            "Encore {X}, where X is its mana value. (Exile it and pay its encore cost: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        )
        .x_is(|q, asker, _| q.mana_value(asker.source)),
    ],
    ..oracle::GRAYWATERS_FIXER
};
