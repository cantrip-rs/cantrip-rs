use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

const DEATHTOUCH: u128 = Keywords::of(&[Keyword::Deathtouch]).0;

/// Deathtouch is a core keyword. "Whenever this creature attacks, another target Assassin you control gains deathtouch until end of
/// turn." (CR 508.1m, 611.2a, 205.3m).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::first_target_gains_until_end_of_turn::<DEATHTOUCH>,
        "Whenever this creature attacks, another target Assassin you control gains deathtouch until end of turn.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Assassin) }>)])],
    ..oracle::POISON_BLADE_MENTOR
};
