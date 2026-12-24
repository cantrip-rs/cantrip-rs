use cantrip_api::*;
use cantrip_mechanics::{demonstrate, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target nonland permanent. Its controller creates two Treasure tokens." (CR 701.8, 111.10a): the player who controlled it
/// as the spell resolved (CR 608.2h) makes both Treasures at once, whether or not the permanent could be destroyed. With its only
/// target illegal the spell does nothing (CR 608.2b).
fn destroy_then_its_controller_makes_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.destroy(permanent);
    tokens::create_by_rule(g, controller, &tokens::TREASURE, 2, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], destroy_then_its_controller_makes_two_treasures),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)")],
    ..oracle::EXCAVATION_TECHNIQUE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
