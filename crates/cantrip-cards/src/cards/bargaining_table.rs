use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

fn an_opponent(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

fn cards_in_their_hand(q: &dyn Query, _: &Asker, player: PlayerId) -> u32 {
    q.state().zone(Zone::hand(player)).len() as u32
}

/// "X is the number of cards in an opponent's hand." (CR 107.3c, 601.2b by way of 602.2b): the opponent is chosen as the ability is
/// activated and is not a target (ruling 2004-10-04); X is their hand then, whatever it holds later.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        effects::draw_a_card,
        "{X}, {T}: Draw a card. X is the number of cards in an opponent's hand.",
    )
    .x_is_of_a_player(an_opponent, cards_in_their_hand)],
    ..oracle::BARGAINING_TABLE
};
