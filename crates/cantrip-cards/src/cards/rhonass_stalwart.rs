use cantrip_api::*;
use cantrip_mechanics::combat::{self, NO_POWER_TWO_OR_LESS_BLOCKERS};
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

/// "When you do, it gets +1/+1 until end of turn and can't be blocked by creatures with power 2 or less this turn." The pump and
/// the block restriction are one instruction about this creature (CR 611.2c, 509.1b).
fn pump_and_no_small_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::this_gets::<1, 1>(g, item)?;
        combat::this_gets_its_block_rule_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        pump_and_no_small_blockers,
        "You may exert this creature as it attacks. When you do, it gets +1/+1 until end of turn and can't be blocked by creatures with power 2 or less this turn.",
    )],
    lasting_block_rules: &[NO_POWER_TWO_OR_LESS_BLOCKERS],
    ..oracle::RHONASS_STALWART
};
