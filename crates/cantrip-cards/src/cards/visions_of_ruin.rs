use cantrip_api::*;
use cantrip_mechanics::{commander, each_opponent_sacrifices_choices, flashback, tokens};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices an artifact. For each artifact sacrificed this way, you create a Treasure token." (CR 701.21a, 101.4):
/// an opponent with no artifact sacrifices none, and the Treasures are made together, one for each artifact that was.
fn visions_of_ruin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = each_opponent_sacrifices_choices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Artifact))?;
    tokens::create(g, item.controller, &tokens::TREASURE, sacrificed.len() as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], visions_of_ruin),
    ways: &[flashback::way(cost("{8}{R}{R}"), "Flashback {8}{R}{R}").cost_change(commander::less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_RUIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
