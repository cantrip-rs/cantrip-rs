use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. All creatures able to block it this turn do so." (CR 611.2a, 509.1c, 611.2c): the pump
/// is the shared `effects::target_creature_gets`, and the all-block requirement is the shared `combat` rule on the same target.
fn pump_and_all_creatures_able_to_block_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 3>(g, item)?;
    g.end_sentence();
    combat::all_creatures_able_to_block_target_do_so(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_all_creatures_able_to_block_it),
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    ..oracle::DECLARE_DOMINANCE
};
