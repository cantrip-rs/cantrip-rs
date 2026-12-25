use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{R}")), "Evoke {R}")],
    abilities: &[
        evoke::sacrifice_trigger("When Inner-Flame Acolyte enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::target_creature_gets_and_gains_haste::<2, 0>, "When this creature enters, target creature gets +2/+0 and gains haste until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::INNER_FLAME_ACOLYTE
};
