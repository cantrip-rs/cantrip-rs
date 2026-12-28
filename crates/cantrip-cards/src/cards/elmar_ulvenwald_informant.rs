use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your second spell each turn, untap target creature, then investigate." (CR 701.16a, 701.26b, 608.2b). The
/// creature is the ability's only target and "then investigate" has none of its own, so when the creature is illegal as the
/// trigger resolves, the whole ability doesn't resolve (CR 608.2b): the engine fizzles it before this runs, so no Clue is made.
/// Partner—Friends forever is characteristics only (CR 702.124a), so it needs no ability here.
fn untap_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(creature);
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_YOUR_SECOND_SPELL, untap_then_investigate, "Whenever you cast your second spell each turn, untap target creature, then investigate.")
        .targets(&[targets::CREATURE])],
    ..oracle::ELMAR_ULVENWALD_INFORMANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
