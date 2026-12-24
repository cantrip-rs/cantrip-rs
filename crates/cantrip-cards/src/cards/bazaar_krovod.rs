use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, another target attacking creature gets +0/+2 until end of turn. Untap that creature." (CR 608.2c,
/// 611.2a, 701.26b): the target is still attacking once it untaps, for untapping does not remove it from combat (CR 506.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::another_attacking_creature_gets_and_untaps::<0, 2>,
        "Whenever this creature attacks, another target attacking creature gets +0/+2 until end of turn. Untap that creature.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE])],
    ..oracle::BAZAAR_KROVOD
};
