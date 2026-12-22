use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_FROM_A_GRAVEYARD,
            effects::exile_first_target,
            "Exile Cannon \u{2014} When this creature enters from a graveyard, exile up to one target nonland permanent.",
        )
        .targets(&[targets::NONLAND_PERMANENT.optional()]),
        unearth::ability(mana("{7}"), "Unearth {7}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::CANOPTEK_TOMB_SENTINEL
};
