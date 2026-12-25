use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "You may discard a card. If you do, this creature gets +3/+0 until end of turn" (CR 608.2c, 701.9): the discard is chosen as the
/// ability resolves, and the pump follows only if a card was discarded.
fn discard_a_card_for_a_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        effects::this_gets::<3, 0>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        discard_a_card_for_a_pump,
        "At the beginning of combat on your turn, you may discard a card. If you do, this creature gets +3/+0 until end of turn.",
    )],
    ..oracle::FURYBLADE_VAMPIRE
};
