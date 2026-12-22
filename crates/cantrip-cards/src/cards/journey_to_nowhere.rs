use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_first_target_with_this, "When this enchantment enters, exile target creature.")
            .targets(&[targets::CREATURE]),
        triggered(triggers::THIS_LEAVES, effects::return_exiled_to_battlefield, "When this enchantment leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    ],
    ..oracle::JOURNEY_TO_NOWHERE
};
