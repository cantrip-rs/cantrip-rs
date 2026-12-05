use cantrip_api::*;
use cantrip_mechanics::attach::{equip, equipment_you_control_enters};
use cantrip_mechanics::effects::may_draw_a_card;
use cantrip_mechanics::statics::{artifacts_you_control, grant_delayed_ability};
use cantrip_oracle as oracle;

/// "Metalcraft — Equipment you control have equip {0} as long as you control three or more artifacts." (CR 613.1f, 604.1):
/// every Equipment under its controller's control, judged as the earlier layers made it, while that player has three or more
/// artifacts as the earlier layers made them, the Paladin among them only if something made it one. Metalcraft is an
/// ability word and means nothing itself (CR 207.2c): the condition is the text's. Each such Equipment has the granted
/// equip beside its own, and any of them may be activated (CR 702.6d).
fn equipment_you_control_with_metalcraft(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.has_subtype(Subtype::Equipment) && view.controller(affected) == view.controller(source) && artifacts_you_control(view, source) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, equipment_you_control_enters), may_draw_a_card, "Whenever an Equipment you control enters, you may draw a card.")],
    // The equip {0} the static grants (CR 702.6a: "[Cost]: Attach this permanent to target creature you control. Activate
    // only as a sorcery."), the Equipment's own ability once granted (CR 113.10), so its source and "this permanent" are the
    // Equipment (CR 113.7).
    delayed: &[equip(mana("{0}"), "Equip {0}")],
    statics: &[static_ability(
        Layer::Ability,
        equipment_you_control_with_metalcraft,
        grant_delayed_ability,
        "Metalcraft \u{2014} Equipment you control have equip {0} as long as you control three or more artifacts.",
    )],
    ..oracle::PURESTEEL_PALADIN
};
