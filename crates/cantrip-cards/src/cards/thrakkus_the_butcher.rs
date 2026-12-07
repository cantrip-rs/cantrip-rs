use cantrip_api::*;
use cantrip_mechanics::{double, triggers};
use cantrip_oracle as oracle;

/// "Double the power of each Dragon you control until end of turn": the Dragons are those the controller has as the ability
/// resolves (Thrakkus itself among them), Dragon read through the words of this card's text (CR 612.2); each one's power is
/// read once as it resolves and fixed (CR 701.10b, 608.2h).
fn double_power_of_each_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let dragons: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(dragon)).collect();
    double::power_of_each(g, item.object, &dragons);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, double_power_of_each_dragon, "Whenever Thrakkus attacks, double the power of each Dragon you control until end of turn.")],
    ..oracle::THRAKKUS_THE_BUTCHER
};
