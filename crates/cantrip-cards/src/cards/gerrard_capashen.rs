use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you gain 1 life for each card in target opponent's hand" (CR 119.3, 603.2, 608.2b): the target is
/// chosen as the trigger goes on the stack, and the cards are counted as it resolves. With the opponent gone, nothing happens.
fn gain_one_life_per_card_in_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = cards_in_hand(g, opponent) as i32;
    g.gain_life(item.controller, cards);
    Ok(())
}

/// "Activate only if Gerrard Capashen is attacking" (CR 602.5b): asked as the ability is activated, and not again as it resolves.
fn gerrard_is_attacking(q: &dyn Query, asker: &Asker) -> bool {
    q.is_attacking(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            gain_one_life_per_card_in_their_hand,
            "At the beginning of your upkeep, you gain 1 life for each card in target opponent's hand.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{3}{W}"),
            effects::tap_targets,
            "{3}{W}: Tap target creature. Activate only if Gerrard Capashen is attacking.",
        )
        .targets(&[targets::CREATURE])
        .condition(gerrard_is_attacking),
    ],
    ..oracle::GERRARD_CAPASHEN
};
