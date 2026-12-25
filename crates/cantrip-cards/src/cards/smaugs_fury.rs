use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+0 and gains reach and first strike until end of turn" (CR 611.2a): one instruction, applied to the
/// creature at once. Nothing happens if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::targets_get_and_gain_keywords(g, item, 3, 0, &[Keyword::Reach, Keyword::FirstStrike])),
    ..oracle::SMAUGS_FURY
};
