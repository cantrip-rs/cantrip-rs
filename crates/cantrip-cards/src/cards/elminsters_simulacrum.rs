use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "For each opponent, you create a token that's a copy of up to one target creature that player controls" (CR 707.2, 608.2b): of each
/// target still legal, all at once, under the spell's controller.
fn copy_one_of_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<(Copiable, PlayerId)> =
        targets::legal_objects(g, item).into_iter().map(|id| (g.copiable_values(id), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Choose up to one target creature {player} controls")],
        copy_one_of_each_opponent,
    ),
    ..oracle::ELMINSTERS_SIMULACRUM
};
