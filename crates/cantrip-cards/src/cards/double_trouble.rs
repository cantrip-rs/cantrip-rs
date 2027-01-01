use cantrip_api::*;
use cantrip_mechanics::double;
use cantrip_oracle as oracle;

/// "Double the power of each creature you control until end of turn" (CR 701.10b-c, 608.2h): the creatures you control as it
/// resolves, each getting +X/+0 for the power it has then.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    double::power_of_each(g, item.object, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DOUBLE_TROUBLE };
