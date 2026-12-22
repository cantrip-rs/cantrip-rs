use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Overbeing of Myth's power and toughness are each equal to the number of cards in your hand" (CR 604.3, 613.4a): a
/// characteristic-defining ability. "Your" hand is its controller's (CR 109.5).
fn power_and_toughness_are_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().zone(Zone::hand(q.controller(source))).len();
    chars.power = Some(n as i32);
    chars.toughness = Some(n as i32);
}

/// "At the beginning of your draw step, draw an additional card." (CR 603.2, 121.1): one extra card beside the
/// turn-based draw.
fn draw_an_additional_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_your_hand,
        "Overbeing of Myth's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0),
    ],
    abilities: &[
        triggered(
        triggers::YOUR_DRAW_STEP,
        draw_an_additional_card,
        "At the beginning of your draw step, draw an additional card.",
    ),
    ],
    ..oracle::OVERBEING_OF_MYTH
};
