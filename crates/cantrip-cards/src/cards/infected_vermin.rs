use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_threshold};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{B}"),
            effects::damage_each_creature_and_player::<1>,
            "{2}{B}: This creature deals 1 damage to each creature and each player.",
        ),
        ability(
            cost("{3}{B}"),
            effects::damage_each_creature_and_player::<3>,
            "Threshold \u{2014} {3}{B}: This creature deals 3 damage to each creature and each player. Activate only if there are seven or more cards in your graveyard.",
        )
        .condition(you_have_threshold),
    ],
    ..oracle::INFECTED_VERMIN
};
