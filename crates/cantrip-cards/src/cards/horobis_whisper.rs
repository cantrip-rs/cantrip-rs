use cantrip_api::*;
use cantrip_mechanics::{destroy_target, lands::sub, statics, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature" (CR 115.1), its color word read as this spell's text has it now (CR 612.2).
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature) && !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "If you control a Swamp, destroy target nonblack creature": the Swamp is looked for as the text is carried out (CR 608.2c),
/// so the spell may be cast without one.
fn whisper(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if statics::you_control_a::<{ sub(Subtype::Swamp) }>(g, &g.item_asker(item, item.controller)) {
        destroy_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonblack_creature)], whisper),
    splice: Some(Splice::onto_arcane(exile_from_graveyard(4))),
    ..oracle::HOROBIS_WHISPER
};
