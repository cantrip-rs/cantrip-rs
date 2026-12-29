use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::other_creatures_get::<-2, -2>, "When this creature enters, all other creatures get -2/-2 until end of turn."),
        triggered(triggers::ANOTHER_CREATURE_DIES, effects::you_get_energy::<1>, "Whenever another creature dies, you get {E} (an energy counter)."),
        ability(
            cost("{2}{B}").and(Cost::pay_energy(4)),
            effects::return_first_target_to_battlefield_tapped,
            "{2}{B}, Pay {E}{E}{E}{E}: Put target creature card from a graveyard onto the battlefield tapped under your control.",
        )
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::DEMON_OF_DARK_SCHEMES
};
