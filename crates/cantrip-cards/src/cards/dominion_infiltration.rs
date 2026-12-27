use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets};
use cantrip_oracle as oracle;

/// "For each of them, create a token that's a copy ... except it has changeling. Those tokens gain haste." Changeling
/// is part of each token's copiable values; haste is granted separately (CR 702.73a, 707.2, 707.9a, 611.2a).
fn infiltration(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targets = targets::legal_objects(g, item);
    let copies: Vec<_> = targets
        .iter()
        .map(|&id| (g.copiable_values(id).with_keyword(Keyword::Changeling), item.controller))
        .collect();
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS.counted()], infiltration),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those tokens at the beginning of the next end step.")],
    ..oracle::DOMINION_INFILTRATION
};
