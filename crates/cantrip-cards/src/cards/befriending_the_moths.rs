use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "I, II \u{2014} Target creature you control gets +1/+1 and gains flying until end of turn.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::target_creature_gets_and_gains_flying::<1, 1>, TEXT).targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(2, effects::target_creature_gets_and_gains_flying::<1, 1>, TEXT).targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    ..oracle::BEFRIENDING_THE_MOTHS
};
