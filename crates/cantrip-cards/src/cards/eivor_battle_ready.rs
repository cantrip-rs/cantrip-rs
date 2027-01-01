use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "It deals damage equal to the number of Equipment you control to each opponent." (CR 120.2, 608.2h): counted as the ability
/// resolves, the type read through this card's text (CR 612); the opponents are dealt it together, by Eivor as it last was
/// if it has left.
fn damage_for_each_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let equipment = g.words(item.object).subtype(Subtype::Equipment);
    let many = permanents_with_subtype_you_control(g, item.controller, equipment) as u32;
    effects::damage_each_opponent(g, item, many);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        damage_for_each_equipment,
        "Whenever Eivor attacks, it deals damage equal to the number of Equipment you control to each opponent.",
    )],
    ..oracle::EIVOR_BATTLE_READY
};
