use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains flying and first strike until end of turn." (CR 611.2a, 702.7, 702.9, 608.2b). Replicate (CR
/// 702.56a) copies it for each time its replicate cost was paid.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| {
        effects::targets_get_and_gain_keywords(g, item, 1, 0, &[Keyword::Flying, Keyword::FirstStrike])
    }),
    kicker: multikicker(mana("{U}{R}")),
    abilities: &[replicate::trigger("Replicate {U}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::LEAP_OF_FLAME
};
