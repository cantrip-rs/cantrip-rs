use cantrip_api::*;
use cantrip_mechanics::{lands, protection, statics, targets, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Other Knights you control get +2/+2 and have protection from Assassins.";

/// "... for each opponent, exile up to one target creature that player controls until Haytham Kenway leaves the battlefield"
/// (CR 610.3): the targets still legal as it resolves are exiled together and return when he leaves; nothing is exiled if he
/// has already left (CR 610.3b).
fn exile_until_it_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = targets::legal_objects(g, item);
    g.exile_with(&objects, g.linked(item), true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): protection in layer 6, then +2/+2 in layer 7c.
    statics: &[
        protection::from_subtype::<{ Subtype::Assassin as u16 }>("Protection from Assassins"),
        static_ability(
            Layer::Ability,
            statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
            protection::from_subtype_apply::<{ lands::sub(Subtype::Assassin) }>,
            TEXT,
        ),
        static_ability(Layer::PtModify, statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>, statics::plus_pt::<2, 2>, TEXT)
            .continues(),
    ],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_until_it_leaves,
        "When Haytham Kenway enters, for each opponent, exile up to one target creature that player controls until Haytham Kenway leaves the battlefield.",
    )
    .targets(&[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to exile")])],
    ..oracle::HAYTHAM_KENWAY
};
