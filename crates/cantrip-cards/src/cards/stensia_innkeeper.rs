use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target land an opponent controls" (CR 115.1, 109.5): a land that is also a permanent an opponent of the ability's controller controls.
fn land_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::LAND.filter)(q, asker, t) && (targets::PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::tap_and_keep_tapped,
        "When this creature enters, tap target land an opponent controls. That land doesn't untap during its controller's next untap step.",
    )
    .targets(&[target(land_an_opponent_controls)])],
    ..oracle::STENSIA_INNKEEPER
};
