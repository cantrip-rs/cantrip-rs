use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Sarkhan deals 1 damage to each opponent and each creature your opponents control." (CR 120.2): all of it at once.
fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_each_creature_they_control(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), plus_two, "+2: Sarkhan deals 1 damage to each opponent and each creature your opponents control."),
        ability(loyalty(-3), effects::damage_first_target::<4>, "\u{2212}3: Sarkhan deals 4 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        ability(
            loyalty(-9),
            library::put_any_number_of_dragon_creature_cards_onto_battlefield,
            "\u{2212}9: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::SARKHAN_DRAGONSOUL
};
