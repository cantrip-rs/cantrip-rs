use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    cost_changes: &[cost_reduction::creature_spells_you_cast_cost_less::<1>],
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    ..oracle::KRALLENHORDE_HOWLER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{G}"),
            library::look_for_a_creature_rest_on_the_bottom_in_any_order::<3>,
            "{2}{G}: Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::DUSKWATCH_RECRUITER
};
