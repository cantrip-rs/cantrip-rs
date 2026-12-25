use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The card keywords list replaces the JSON one, so both keywords are restated.
    // "This creature doesn't untap during your untap step." (CR 502.3)
    // "This creature can't be blocked except by three or more creatures."
    keywords: Keywords::of(&[Keyword::DoesNotUntap, Keyword::CantBeBlockedExceptByThreeOrMore]),
    abilities: &[ability(
        Cost::pay_life(8),
        effects::untap_self,
        "Pay 8 life: Untap this creature.",
    )],
    ..oracle::PHYREXIAN_COLOSSUS
};
