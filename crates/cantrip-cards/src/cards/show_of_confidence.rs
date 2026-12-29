use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy it for each other instant and sorcery spell you've cast this turn. You may choose new targets for the copies." (CR 707.10,
/// 707.10c, 608.2h): counted as the ability resolves, so a spell cast in response to it counts, as does one countered since; a copy was
/// not cast, and counts for nothing.
fn copy_for_each_other_instant_and_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g
        .history()
        .casts_by(item.controller)
        .filter(|c| c.spell != item.object && (c.is(CardType::Instant) || c.is(CardType::Sorcery)))
        .count();
    g.copy_spell_times(item.object, item.controller, true, others as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE],
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
    ),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_for_each_other_instant_and_sorcery,
        "When you cast this spell, copy it for each other instant and sorcery spell you've cast this turn. You may choose new targets for the copies.",
    )],
    ..oracle::SHOW_OF_CONFIDENCE
};
