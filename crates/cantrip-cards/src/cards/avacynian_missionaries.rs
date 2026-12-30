use cantrip_api::*;
use cantrip_mechanics::attach::is_equipped;
use cantrip_mechanics::{effects, may_exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

/// "If this creature is equipped" (CR 301.5a, 603.4): asked as the ability triggers and again as it resolves.
fn this_is_equipped(q: &dyn Query, me: &Asker) -> bool {
    is_equipped(q, me.source)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TRANSFORMS,
        may_exile_target_until_leaves_effect,
        "When this creature transforms into Lunarch Inquisitors, you may exile another target creature until this creature leaves the battlefield.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::LUNARCH_INQUISITORS
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::transform_self,
        "At the beginning of your end step, if this creature is equipped, transform it.",
    )
    .condition(this_is_equipped)],
    back: Some(&BACK),
    ..oracle::AVACYNIAN_MISSIONARIES
};
