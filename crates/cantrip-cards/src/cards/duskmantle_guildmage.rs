use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "{1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life." (CR 603.7,
/// 603.7b): the card's delayed ability triggers for each such card until the turn ends, and once more for each further time this
/// ability has resolved (the rulings).
fn whenever_a_card_is_put_into_an_opponents_graveyard_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{U}{B}"),
            whenever_a_card_is_put_into_an_opponents_graveyard_this_turn,
            "{1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life.",
        ),
        ability(cost("{2}{U}{B}"), effects::target_player_mills::<2>, "{2}{U}{B}: Target player mills two cards.").targets(&[targets::PLAYER]),
    ],
    delayed: &[triggered(
        triggers::CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
        effects::that_player_loses_life::<1>,
        "Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life.",
    )],
    ..oracle::DUSKMANTLE_GUILDMAGE
};
