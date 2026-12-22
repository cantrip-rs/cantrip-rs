use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step."
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[ability(cost("{2}, {Q}"), effects::plus_one_counter_on_this, "{2}, {Q}: Put a +1/+1 counter on this creature.")],
    ..oracle::FARMSTEAD_GLEANER
};
