use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{U}{U}, {T}: Counter target spell." (CR 115.1, 602.2): the spell is countered as the ability resolves; a spell that
/// has left the stack by then is no target. Vodalian Mage prints the same activation with a cheaper cost and an "unless" clause.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}{U}").and(TAP),
        effects::counter_first_target,
        "{2}{U}{U}, {T}: Counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::ERTAI_WIZARD_ADEPT
};
