use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, statics};
use cantrip_oracle as oracle;

/// "Draw three cards. If you control no artifacts, discard a card" (CR 121.1, 701.9a): the controller draws three, then discards a card
/// if they control no artifact as it resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    let asker = Asker::spell(item.object, item.controller);
    if statics::you_control_no_card_type::<{ CardType::Artifact as u8 }, false>(&*g, &asker) {
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::TEZZERETS_AMBITION
};
