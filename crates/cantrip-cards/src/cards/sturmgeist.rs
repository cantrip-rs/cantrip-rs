use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Sturmgeist's power and toughness are each equal to the number of cards in your hand" (CR 604.3, 613.4a): a
/// characteristic-defining ability. "Your" hand is its controller's (CR 109.5).
fn power_and_toughness_are_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().zone(Zone::hand(q.controller(source))).len();
    chars.power = Some(n as i32);
    chars.toughness = Some(n as i32);
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_your_hand,
        "Sturmgeist's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0),
    ],
    abilities: &[
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| effects::draw(g, item, 1), "Whenever this creature deals combat damage to a player, draw a card."),
    ],
    ..oracle::STURMGEIST
};
