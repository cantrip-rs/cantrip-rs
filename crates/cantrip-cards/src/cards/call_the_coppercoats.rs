use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose any number of target opponents. Create X 1/1 white Human Soldier creature tokens, where X is the number of creatures those
/// opponents control." (CR 608.2b, 608.2h, 111.2): X is counted once as the spell resolves, over the opponents still legal targets.
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = count_u32(effects::creatures_target_players_control(g, item));
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{W} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{W}"))],
    spell: spell(&[targets::OPPONENT.between(0, TargetSpec::ANY_NUMBER)], call),
    ..oracle::CALL_THE_COPPERCOATS
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
