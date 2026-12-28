use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets};
use cantrip_oracle as oracle;

/// "Raid — If you attacked this turn, you may pay {U} rather than pay this spell's mana cost. Counter target spell." (CR 118.9):
/// the {U} alternative is offered only when the raid condition holds, read as the cast is asked.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[way(cost("{U}"), ZoneKind::Hand, "Pay {U}").condition(raid::you_attacked_this_turn)],
    ..oracle::ADMIRALS_ORDER
};
