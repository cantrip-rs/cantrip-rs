use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step."
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[ability(cost("{3}"), effects::untap_self, "{3}: Untap this creature.")],
    ..oracle::DEPTH_CHARGE_COLOSSUS
};
