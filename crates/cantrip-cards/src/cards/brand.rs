use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Gain control of all permanents you own. (This effect lasts indefinitely.)" (CR 108.3, 611.2a): the permanents its controller
/// owns as it resolves, whoever controls them, in one action. One that enters later is not affected (CR 611.2c).
fn gain_control_of_all_permanents_you_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owned: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).owner == item.controller).collect();
    g.gain_control_of_all(item.object, &owned, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_control_of_all_permanents_you_own),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::BRAND
};
