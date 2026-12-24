use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::may_untap_this_if_tapped,
            "Whenever you cast an instant or sorcery spell, you may untap this creature.",
        ),
    ],
    ..oracle::GELECTRODE
};
