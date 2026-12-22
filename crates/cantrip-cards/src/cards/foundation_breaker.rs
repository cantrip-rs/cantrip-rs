use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::evoke;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        evoke::sacrifice_trigger("When Foundation Breaker enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(triggers::THIS_ENTERS, effects::may_destroy_first_target, "When this creature enters, you may destroy target artifact or enchantment.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    ],
    ways: &[
        evoke::way(Cost::mana(mana("{1}{G}")), "Evoke {1}{G}"),
    ],
    ..oracle::FOUNDATION_BREAKER
};
