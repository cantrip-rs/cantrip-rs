use cantrip_api::*;
use cantrip_mechanics::{copy, statics, triggers};
use cantrip_oracle as oracle;

const HERD: [Subtype; 3] = [Subtype::Pegasus, Subtype::Unicorn, Subtype::Horse];

/// "Whenever you cast a Pegasus, Unicorn, or Horse creature spell" (CR 603.2, 601.2i): once for a spell of several of the types, the
/// words read through this creature's text (CR 612). The ability is about the spell.
fn you_cast_a_pegasus_unicorn_or_horse(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, me, event)?;
    let spell = q.chars(fired.subject.object()?);
    let words = q.words(me.source);
    HERD.iter().any(|&kind| spell.has_subtype(words.subtype(kind))).then_some(fired)
}

/// "Other Pegasi, Unicorns, and Horses you control" (CR 613.4c): permanents of any of the types, each once.
fn other_pegasi_unicorns_and_horses_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = view.words(source);
    affected != source && view.controller(affected) == view.controller(source) && HERD.iter().any(|&kind| so_far.has_subtype(words.subtype(kind)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_pegasus_unicorn_or_horse),
        copy::copy_that_spell,
        "Whenever you cast a Pegasus, Unicorn, or Horse creature spell, copy it. (The copy becomes a token.)",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        other_pegasi_unicorns_and_horses_you_control,
        statics::plus_pt::<1, 1>,
        "Other Pegasi, Unicorns, and Horses you control get +1/+1.",
    )],
    ..oracle::THURID_MARE_OF_DESTINY
};
