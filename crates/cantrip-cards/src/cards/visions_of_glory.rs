use cantrip_api::*;
use cantrip_mechanics::{commander, creatures_you_control, flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human creature token for each creature you control" (CR 111.1, 608.2h): counted once, as this resolves.
fn create_a_human_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creatures_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::HUMAN, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_human_for_each_creature),
    ways: &[flashback::way(cost("{8}{W}{W}"), "Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)").cost_change(commander::less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_GLORY
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
