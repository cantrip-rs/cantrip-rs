use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw a card, put a +1/+1 counter on each other Merfolk and/or Knight you control" (CR 603.2, 122.1): the
/// creatures are the ones its controller has as the ability resolves (CR 608.2c), any permanent with either type counting, and
/// the Wave-Knight itself is left out. Both types are read through its words (CR 612.2).
fn counter_on_each_other_merfolk_or_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (merfolk, knight) = (g.words(item.object).subtype(Subtype::Merfolk), g.words(item.object).subtype(Subtype::Knight));
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && {
            let chars = g.chars(id);
            chars.has_subtype(merfolk) || chars.has_subtype(knight)
        })
        .collect();
    effects::counters_on_each(g, &others, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_A_CARD,
        counter_on_each_other_merfolk_or_knight,
        "Whenever you draw a card, put a +1/+1 counter on each other Merfolk and/or Knight you control.",
    )],
    ..oracle::VODALIAN_WAVE_KNIGHT
};
