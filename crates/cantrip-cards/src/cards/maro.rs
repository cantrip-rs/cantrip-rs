use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Maro's power and toughness are each equal to the number of cards in your hand" (CR 604.3, 613.4a): a
/// characteristic-defining ability. "Your" hand is its controller's (CR 109.5).
fn power_and_toughness_are_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().zone(Zone::hand(q.controller(source))).len();
    chars.power = Some(n as i32);
    chars.toughness = Some(n as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_your_hand,
        "Maro's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0),
    ],
    ..oracle::MARO
};
