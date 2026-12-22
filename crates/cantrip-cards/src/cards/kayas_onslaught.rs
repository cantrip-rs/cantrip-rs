use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 and gains double strike until end of turn." (CR 702.4a, 611.2a). Foretell {W} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::targets_get_and_gain(g, item, 1, 1, Keyword::DoubleStrike)),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{W}")),
    ..oracle::KAYAS_ONSLAUGHT
};
