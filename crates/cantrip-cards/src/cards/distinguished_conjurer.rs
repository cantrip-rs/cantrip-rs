use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_target_0, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            effects::gain_life_amount::<1>,
            "Whenever another creature you control enters, you gain 1 life.",
        ),
        ability(cost("{4}{W}").and(TAP), exile_and_return_target_0, "{4}{W}, {T}: Exile another target creature you control, then return it to the battlefield under its owner's control.")
            .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::DISTINGUISHED_CONJURER
};
