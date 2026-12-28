use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You draw three cards and you lose 3 life." (CR 121.1, 119.3): the life is lost even when the library held fewer than three cards (CR 121.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    g.lose_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ANCIENT_CRAVING };
