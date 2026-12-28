use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker. Its controller investigates." (CR 701.8, 701.16a, 608.2h): the target's controller is
/// read before the destroy, and that player investigates whether or not the permanent was destroyed (indestructible). An illegal
/// target does nothing at all (CR 608.2b), so no Clue is made.
fn destroy_and_its_controller_investigates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(target);
    g.destroy(target);
    tokens::investigate(g, controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_and_its_controller_investigates),
    ..oracle::FATEFUL_ABSENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
