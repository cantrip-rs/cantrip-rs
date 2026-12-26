use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Roll a d4 and create a number of Treasure tokens equal to the result. The player to your right gains control of this artifact"
/// (CR 706.2, 111.10a): the tokens are the activating player's, whoever has the Purse afterwards.
fn roll_treasures_then_pass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let result = g.roll_die(item.controller, 4).result;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, result.max(0) as u32, false)?;
    effects::player_to_your_right_gains_control_of_this(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        roll_treasures_then_pass,
        "{1}, {T}: Roll a d4 and create a number of Treasure tokens equal to the result. The player to your right gains control of this artifact.",
    )],
    ..oracle::BUCKNARDS_EVERFULL_PURSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
