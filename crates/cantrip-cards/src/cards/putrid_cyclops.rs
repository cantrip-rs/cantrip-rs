use cantrip_api::*;
use cantrip_mechanics::{effects::scry_then_reveal_top, pump, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Scry 1, then reveal the top card of your library. This creature gets -X/-X until end of turn, where X is that card's mana
/// value." (CR 701.22, 202.3): the card on top once the scry is done. With an empty library there is no card and no change.
fn scry_then_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(top) = scry_then_reveal_top::<1>(g, item)? {
        let x = g.mana_value(top) as i32;
        pump(g, item.object, item.object, -x, -x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        scry_then_shrink,
        "When this creature enters, scry 1, then reveal the top card of your library. This creature gets -X/-X until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)",
    )],
    ..oracle::PUTRID_CYCLOPS
};
