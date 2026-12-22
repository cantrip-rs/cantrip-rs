use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, vote};
use cantrip_oracle as oracle;

/// "If denial gets more votes, counter the spell. If duplication gets more votes or the vote is tied, copy the spell. You may
/// choose new targets for the copy."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        effects::counter_first_target(g, item)
    } else {
        copy::copy_target_spell(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], effect),
    labels: &["denial", "duplication"],
    ..oracle::SPLIT_DECISION
};
