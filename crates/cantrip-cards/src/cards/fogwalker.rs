use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target creature an opponent controls doesn't untap during its controller's next untap step" (CR 502.3,
/// 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_doesnt_untap_during_its_controllers_next_untap_step,
        "When this creature enters, target creature an opponent controls doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::FOGWALKER
};
