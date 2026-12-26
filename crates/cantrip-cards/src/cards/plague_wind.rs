use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_oracle as oracle;

/// "Destroy all creatures you don't control. They can't be regenerated" (CR 701.19c): every creature on the battlefield whose
/// controller is not the spell's controller, destroyed at once.
fn destroy_creatures_you_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != you).collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_creatures_you_dont_control),
    ..oracle::PLAGUE_WIND
};
