use cantrip_api::*;
use cantrip_mechanics::triggers::CAST_THIS_SPELL;
use cantrip_mechanics::{casualty, effects};
use cantrip_oracle as oracle;

/// "When you cast this spell, you gain half X life and draw half X cards. Round down each time." (CR 107.1a, 119.3, 121.1,
/// 603.2): X is the one announced for the spell (CR 107.3a), read as the spell on the stack or as it last was there when it was
/// countered in response, since this ability resolves before the spell and even if it is countered (CR 608.2h); each half is
/// rounded down. The life and the cards are one sentence, done in turn.
fn gain_half_x_life_and_draw_half_x_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let half = casualty::x(g, item) / 2;
    effects::gain_life(g, item, half as i32)?;
    effects::draw(g, item, half)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        gain_half_x_life_and_draw_half_x_cards,
        "When you cast this spell, you gain half X life and draw half X cards. Round down each time.",
    )],
    // "This creature enters with X +1/+1 counters on it." (CR 614.1c, 122.6).
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    ..oracle::HYDROID_KRASIS
};
