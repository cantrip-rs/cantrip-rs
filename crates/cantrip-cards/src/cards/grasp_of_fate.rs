use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "... exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield" (CR
/// 610.3): the targets still legal when it resolves are exiled together, and return when the enchantment leaves; nothing is
/// exiled if it has already left (CR 610.3b).
fn exile_until_it_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    g.exile_with(&objects, g.linked(item), true);
    Ok(())
}

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to exile");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_until_it_leaves,
            "When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield. (Those permanents return under their owners' control.)",
        )
        .targets(&[FOR_EACH_OPPONENT]),
    ],
    ..oracle::GRASP_OF_FATE
};
