use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets};
use cantrip_oracle as oracle;

/// "For each of those creatures, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of
/// the next end step" (CR 707.2, 608.2b): one for each target still legal, all at once.
fn copy_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<(Copiable, PlayerId)> =
        targets::legal_objects(g, item).into_iter().map(|id| (g.copiable_values(id), item.controller)).collect();
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL.between(0, 2)], copy_each_target),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::HATE_MIRAGE
};
