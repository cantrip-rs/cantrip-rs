use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain X life and draw X cards." (CR 107.3a, 119.3, 121.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x;
    g.gain_life(item.controller, x as i32);
    g.draw(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SPHINXS_REVELATION };
