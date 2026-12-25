use cantrip_api::*;
use cantrip_mechanics::{effects, targets, your_turn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
        effects::untap_self,
        "{1}, Sacrifice another creature: Untap this creature. Activate only during your turn.",
    )
    .condition(your_turn)],
    ..oracle::CHAINED_BRUTE
};
