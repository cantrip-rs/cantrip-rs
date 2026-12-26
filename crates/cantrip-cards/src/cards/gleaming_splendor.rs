use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You create a Treasure token" (CR 111.10a).
fn create_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_treasure(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::AN_OPPONENT_DRAWS_THEIR_SECOND_CARD, create_treasure, "Whenever an opponent draws their second card each turn, you create a Treasure token."),
        ability(cost("{2}{W}"), effects::target_players_each_draw::<1>, "{2}{W}: Two target players each draw a card.").targets(&[targets::PLAYER.between(2, 2)]),
    ],
    ..oracle::GLEAMING_SPLENDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
