use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "untap target permanent" (CR 701.26b): the target is any permanent, whoever controls it; the untap is not done if the target
/// has become illegal (CR 608.2b). Enrage: CR 207.2c, 603.2c, 510.2, 113.7a.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::untap_targets,
        "Enrage \u{2014} Whenever this creature is dealt damage, untap target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::CACOPHODON
};
