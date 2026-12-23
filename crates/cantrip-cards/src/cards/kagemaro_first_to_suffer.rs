use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "All creatures get -X/-X until end of turn, where X is the number of cards in your hand" (CR 608.2h):
/// the hand is counted once, as the ability resolves.
fn all_creatures_get_minus_x_where_x_is_cards_in_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().zone(Zone::hand(item.controller)).len() as i32;
    effects::pump_all_creatures(g, item.object, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Kagemaro's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(
        cost("{B}").and(SACRIFICE_THIS),
        all_creatures_get_minus_x_where_x_is_cards_in_your_hand,
        "{B}, Sacrifice Kagemaro: All creatures get -X/-X until end of turn, where X is the number of cards in your hand.",
    )],
    ..oracle::KAGEMARO_FIRST_TO_SUFFER
};
