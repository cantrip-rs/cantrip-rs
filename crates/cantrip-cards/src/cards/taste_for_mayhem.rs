use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Hellbent — Enchanted creature gets an additional +2/+0 as long as you have no cards in hand" (CR 402.1, 109.5, 613.4c): the
/// enchanted creature, while the hand of the Aura's controller is empty.
fn enchanted_while_its_controller_has_no_cards_in_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    state.obj(source).attached_to == Some(affected) && state.zone(Zone::hand(state.obj(source).controller)).is_empty()
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 0>, "Enchanted creature gets +2/+0."),
        static_ability(
            Layer::PtModify,
            enchanted_while_its_controller_has_no_cards_in_hand,
            plus_pt::<2, 0>,
            "Hellbent \u{2014} Enchanted creature gets an additional +2/+0 as long as you have no cards in hand.",
        ),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::TASTE_FOR_MAYHEM
};
