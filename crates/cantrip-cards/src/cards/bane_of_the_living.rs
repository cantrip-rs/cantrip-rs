use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "All creatures get -X/-X until end of turn" (CR 611.2c): every creature on the battlefield as this resolves, itself too, X the one chosen
/// for its morph cost.
fn all_creatures_get_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.counted as i32;
    effects::pump_all_creatures(g, item.object, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{X}{B}{B}")), "Morph {X}{B}{B}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, all_creatures_get_minus_x, "When this creature is turned face up, all creatures get -X/-X until end of turn.")
        .counted_by(morph::x_paid_to_turn_it_up)],
    ..oracle::BANE_OF_THE_LIVING
};
