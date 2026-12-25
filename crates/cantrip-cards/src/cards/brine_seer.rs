use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, hand, targets};
use cantrip_oracle as oracle;

/// "{2}{U}, {T}: Reveal any number of blue cards in your hand. Counter target spell unless its controller pays {1} for each card
/// revealed this way." (CR 701.20a, 608.2d, 118.12a): the reveal is chosen as the ability resolves, and the payment is the number
/// revealed, so revealing none asks for {0} and the spell is countered only if its controller cannot pay nothing (never).
fn reveal_blue_cards_and_counter_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = hand::reveal_any_number_of_color(g, item, Color::Blue)?;
    counter_unless_pays(g, item, 0, generic(revealed as u32))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(TAP),
        reveal_blue_cards_and_counter_unless_paid,
        "{2}{U}, {T}: Reveal any number of blue cards in your hand. Counter target spell unless its controller pays {1} for each card revealed this way.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::BRINE_SEER
};
