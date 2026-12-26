use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Counter target spell." (CR 701.6a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[flashback::way(cost("{5}{U}{U}"), "Flashback {5}{U}{U}")],
    ..oracle::FERVENT_DENIAL
};
