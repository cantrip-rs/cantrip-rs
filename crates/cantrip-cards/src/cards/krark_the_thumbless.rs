use cantrip_api::*;
use cantrip_mechanics::copy::copy_the_cast_spell;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, flip a coin. If you lose the flip, return that spell to its owner's hand. If you
/// win the flip, copy that spell, and you may choose new targets for the copy." (CR 705.1, 707.10). It is returned from the stack without
/// being countered; one that has left the stack is not returned (CR 400.7), and is copied as it last was there (CR 608.2h).
fn flip_for_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        return copy_the_cast_spell(g, item);
    }
    effects::return_spell_or_permanent_to_hand(g, spell);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        flip_for_the_spell,
        "Whenever you cast an instant or sorcery spell, flip a coin. If you lose the flip, return that spell to its owner's hand. If you win the flip, copy that spell, and you may choose new targets for the copy.",
    )],
    ..oracle::KRARK_THE_THUMBLESS
};
