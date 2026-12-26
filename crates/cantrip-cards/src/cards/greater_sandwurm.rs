use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by creatures with power 2 or less." (CR 509.1b): checked as blockers are declared, with the
/// power each blocker has then.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::GREATER_SANDWURM
};
