use cantrip_api::*;
use cantrip_mechanics::{attach, effects, triggers};
use cantrip_oracle as oracle;

/// "If you control an Equipment" (CR 603.4): the intervening "if" of the enters trigger, asked of the controller, who must control
/// at least one permanent with the Equipment subtype, attached to a creature or not.
fn you_control_an_equipment(q: &dyn Query, asker: &Asker) -> bool {
    !attach::equipment_controlled(q, asker.controller).is_empty()
}

/// "When this creature enters, if you control an Equipment, draw a card." (CR 603.4): asked as it enters and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::draw_a_card,
        "When this creature enters, if you control an Equipment, draw a card.",
    )
    .condition(you_control_an_equipment)],
    ..oracle::SETTLEMENT_BLACKSMITH
};
