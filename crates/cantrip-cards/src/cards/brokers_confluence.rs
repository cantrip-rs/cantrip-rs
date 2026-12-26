use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets};
use cantrip_oracle as oracle;

/// "Proliferate." (CR 701.34a)
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

/// "Counter target activated or triggered ability" (CR 701.6): a mana ability is never on the stack to be targeted (CR 605.3b).
fn counter_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

/// Choose three; you may choose the same mode more than once (CR 700.2d).
static MODAL: ModalDef = modes(&[
    mode(proliferate, "Proliferate."),
    mode(effects::target_creature_phases_out, "Target creature phases out.").targets(&[targets::CREATURE]),
    mode(counter_ability, "Counter target activated or triggered ability.").targets(&[targets::ACTIVATED_OR_TRIGGERED_ABILITY]),
])
.choose(3, 3)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BROKERS_CONFLUENCE };
