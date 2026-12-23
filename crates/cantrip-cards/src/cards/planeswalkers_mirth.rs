use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, targets};
use cantrip_oracle as oracle;

/// "{3}{W}: Target opponent reveals a card at random from their hand. You gain life equal to that card's mana value." (CR 608.2,
/// 701.20a, 119.3). A land card has mana value 0, so no life is gained from it.
fn target_opponent_reveals_card_gain_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, opponent, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(opponent, &shown);
    g.end_sentence();

    let life = g.mana_value(card) as i32;
    if life > 0 {
        g.gain_life(item.controller, life);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{3}{W}"),
                target_opponent_reveals_card_gain_its_mana_value,
                "{3}{W}: Target opponent reveals a card at random from their hand. You gain life equal to that card's mana value.",
            )
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::PLANESWALKERS_MIRTH
};
