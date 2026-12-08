use cantrip_api::*;
use cantrip_mechanics::{recruit, targets, tokens, triggers};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to exile");

/// "... exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield" (CR
/// 610.3): the targets still legal when it resolves are exiled together, and return when the enchantment leaves; nothing is
/// exiled if it has already left (CR 610.3b).
fn exile_until_it_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    g.exile_with(&objects, g.linked(item), true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_until_it_leaves,
            "When this enchantment enters, for each opponent, exile up to one target nonland permanent that player controls until this enchantment leaves the battlefield.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        triggered(triggers::THIS_ENTERS, recruit::effect, "When this enchantment enters, recruit."),
    ],
    ..oracle::CELEBRATE_THE_MOUNTAIN_KING
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
