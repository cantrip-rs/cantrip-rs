use cantrip_api::*;
use cantrip_mechanics::{chosen_type::target_creature_becomes_type_other_than_wall_until_end_of_turn, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}"), target_creature_becomes_type_other_than_wall_until_end_of_turn, "{1}{U}: Choose a creature type other than Wall. Target creature becomes that type until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::MISTFORM_MUTANT
};
