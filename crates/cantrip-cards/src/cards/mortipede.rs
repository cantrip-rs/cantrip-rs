use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "{2}{G}: All creatures able to block this creature this turn do so." (CR 509.1c, 611.2c): the shared rule of
/// `combat::all_creatures_able_to_block_target_do_so`, with this creature as the one named rather than a target.
fn all_creatures_able_to_block_this_do_so(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::Object(item.object), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}"),
        all_creatures_able_to_block_this_do_so,
        "{2}{G}: All creatures able to block this creature this turn do so.",
    )],
    lasting_rules: &[LastingRule { text: "All creatures able to block this creature this turn do so.", ..combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO }],
    ..oracle::MORTIPEDE
};
