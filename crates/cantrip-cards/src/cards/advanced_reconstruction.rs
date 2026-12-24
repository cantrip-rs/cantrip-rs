use cantrip_api::*;
use cantrip_mechanics::{class, effects, library, triggers};
use cantrip_oracle as oracle;

/// "Mill a card, then exile a card from your graveyard at random. You may play the exiled card this turn" (CR 701.17a, 608.2c,
/// 601.3): the milled card is among those the random choice is made from, and an empty library leaves the others. Only a card that
/// really reached exile can be played.
fn mill_then_exile_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, 1);
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let Some(card) = library::random_of(g, &cards) else { return Ok(()) };
    let exiled = g.exile(card);
    if library::is_still_exiled(g, exiled) {
        g.allow_play(exiled, you, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_FIRST_MAIN_PHASE,
            mill_then_exile_one_at_random,
            "At the beginning of your first main phase, mill a card, then exile a card from your graveyard at random. You may play the exiled card this turn.",
        ),
        class::level_two("{1}{R}", "{1}{R}: Level 2"),
        triggered(
            triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
            effects::damage_each_opponent_n::<2>,
            "Whenever one or more cards leave your graveyard, this Class deals 2 damage to each opponent.",
        )
        .once_per_batch()
        .only_if(class::level_at_least::<2>),
        class::level_three("{1}{R}", "{1}{R}: Level 3"),
    ],
    cost_changes: &[class::spells_from_outside_your_hand_cost_two_less_at_level_three],
    ..oracle::ADVANCED_RECONSTRUCTION
};
