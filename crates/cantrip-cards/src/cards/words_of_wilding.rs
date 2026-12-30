use cantrip_api::*;
use cantrip_mechanics::{replacements, tokens};
use cantrip_oracle as oracle;

/// "... create a 2/2 green Bear creature token instead" (CR 111.1, 614.1a): one Bear, for the player who activated the ability.
fn create_a_bear(_: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    vec![Together::CreateTokens { token: &tokens::BEAR, player: asker.controller, count: 1 }]
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        replacements::make_replacement_this_turn,
        "{1}: The next time you would draw a card this turn, create a 2/2 green Bear creature token instead.",
    )],
    granted_replacements: &[replacements::next_draw_this_turn_instead("instead, create a 2/2 green Bear creature token")
        .then(create_a_bear)
        .text("The next time you would draw a card this turn, create a 2/2 green Bear creature token instead.")],
    ..oracle::WORDS_OF_WILDING
};
