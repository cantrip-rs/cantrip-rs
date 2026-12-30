use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, up to one other target creature has base power and toughness 5/5 until end of turn" (CR 613.4b,
/// 611.2a): the ability's first target, if one was chosen, set in layer 7b.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::set_first_target_base_pt::<5, 5>,
        "Whenever this creature attacks, up to one other target creature has base power and toughness 5/5 until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE.between(0, 1)])],
    ..oracle::CHROME_HOST_HULK
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{U/P}"), effects::transform_self, "{5}{U/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed()],
    back: Some(&BACK),
    ..oracle::GNOTTVOLD_HERMIT
};
