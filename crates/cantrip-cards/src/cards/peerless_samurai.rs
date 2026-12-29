use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_mechanics::triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE;
use cantrip_oracle as oracle;

/// "The next spell you cast this turn costs {1} less to cast." (CR 611.2a, 601.2f, 118.7a): each resolution makes an effect of its
/// own, and the one next spell uses up all of them.
fn next_spell_costs_one_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn_by(item, item.controller, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        next_spell_costs_one_less,
        "Whenever a Samurai or Warrior you control attacks alone, the next spell you cast this turn costs {1} less to cast.",
    )],
    lasting_cost_changes: &[LastingCostChange {
        text: "The next spell you cast this turn costs {1} less to cast.",
        change: cost_reduction::spells_cost_less_by_the_number_fixed,
        next: Some(|_, _| true),
    }],
    ..oracle::PEERLESS_SAMURAI
};
