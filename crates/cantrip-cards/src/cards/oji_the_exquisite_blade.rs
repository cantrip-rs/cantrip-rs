use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_target_0, flurry, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_life_and_scry::<2, 2>, "When Oji enters, you gain 2 life and scry 2."),
        flurry::trigger(
            "Whenever you cast your second spell each turn, exile up to one target creature you control, then return it to the battlefield under its owner's control.",
            exile_and_return_target_0,
        )
        .targets(&[up_to_one(targets::CREATURE_YOU_CONTROL.filter)]),
    ],
    ..oracle::OJI_THE_EXQUISITE_BLADE
};
