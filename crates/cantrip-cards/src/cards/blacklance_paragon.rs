use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target Knight gains deathtouch and lifelink until end of turn." (CR 603.3d, 611.2a): the target is any
/// Knight, including this creature itself and the opponent's Knights; both keywords come from one layer 6 effect on that target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink]).0 }>,
        "When this creature enters, target Knight gains deathtouch and lifelink until end of turn.",
    )
    .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Knight) }>)])],
    ..oracle::BLACKLANCE_PARAGON
};
