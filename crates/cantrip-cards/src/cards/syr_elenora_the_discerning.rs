use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Syr Elenora's power is equal to the number of cards in your hand." Characteristic-defining (CR 604.3, 613.4a): the hand of
/// its controller as it is, counted in the layers. Her toughness is the printed 4, not defined by this ability.
fn power_is_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.power = Some(q.state().zone(Zone::hand(q.controller(source))).len() as i32);
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::spells_your_opponents_cast_that_target_this_cost_more::<2>],
    statics: &[characteristic_defining(Layer::PtDefine, power_is_cards_in_your_hand, "Syr Elenora's power is equal to the number of cards in your hand.").lost_pt(0, 4)],
    abilities: &[triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When Syr Elenora enters, draw a card.")],
    ..oracle::SYR_ELENORA_THE_DISCERNING
};
