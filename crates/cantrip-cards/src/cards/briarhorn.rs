use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::evoke;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        evoke::sacrifice_trigger("When Briarhorn enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::target_creature_gets::<3, 3>, "When this creature enters, target creature gets +3/+3 until end of turn.")
        .targets(&[targets::CREATURE]),
    ],
    ways: &[
        evoke::way(Cost::mana(mana("{1}{G}")), "Evoke {1}{G}"),
    ],
    ..oracle::BRIARHORN
};
