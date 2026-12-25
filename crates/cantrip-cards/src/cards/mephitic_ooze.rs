use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::statics::plus_per_artifact_you_control;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature gets +1/+0 for each artifact you control." (CR 613.4c), as Nim Grotesque prints it.
    statics: &[static_ability(Layer::PtModify, itself, plus_per_artifact_you_control::<1, 0>, "This creature gets +1/+0 for each artifact you control.")],
    // "Whenever this creature deals combat damage to a creature, destroy that creature. The creature can't be regenerated." (CR
    // 603.2, 701.8, 701.19c): the shared `effects::destroy_subject_no_regen`, which Dripping Dead prints too.
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_A_CREATURE, effects::destroy_subject_no_regen, "Whenever this creature deals combat damage to a creature, destroy that creature. The creature can't be regenerated.")],
    ..oracle::MEPHITIC_OOZE
};
