use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 1/1 colorless Soldier artifact creature tokens, where X is the number of Soldiers you control" (CR 608.2h): counted
/// as this resolves, Myrel among them while still here, and all the tokens made at once.
fn a_soldier_for_each_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.words(item.object).subtype(Subtype::Soldier);
    let x = permanents_with_subtype_you_control(g, item.controller, soldier) as u32;
    tokens::create(g, item.controller, &tokens::SOLDIER_ARTIFACT, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cast_rules: &[statics::opponents_cant_cast_spells_during_your_turn],
    activation_rules: &[statics::opponents_cant_activate_permanent_abilities_during_your_turn],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        a_soldier_for_each_soldier,
        "Whenever Myrel attacks, create X 1/1 colorless Soldier artifact creature tokens, where X is the number of Soldiers you control.",
    )],
    ..oracle::MYREL_SHIELD_OF_ARGIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
