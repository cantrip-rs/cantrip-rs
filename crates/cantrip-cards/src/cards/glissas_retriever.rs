use cantrip_api::*;
use cantrip_mechanics::{effects, players, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, exile it. When you do, ..." (CR 603.12): the second ability triggers only if the card was exiled from where
/// it went.
fn exile_it_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::exile_what_it_became(g, item.object).is_empty() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(g.card_id(&CARD), 0), Target::None);
    }
    Ok(())
}

/// "Where X is the number of opponents who have three or more poison counters" (CR 107.3i, 603.3d): counted as the targets are chosen.
fn corrupted_opponents(q: &dyn Query, asker: &Asker) -> u32 {
    players::opponents_with_three_or_more_poison_counters(q, asker.controller).len() as u32
}

/// Haste is printed; toxic 3 is `toxic`, the core's.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Haste, Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_when_you_do,
        "Corrupted \u{2014} When this creature dies, exile it. When you do, return up to X target cards from your graveyard to your hand, where X is the number of opponents who have three or more poison counters.",
    )],
    delayed: &[delayed_trigger(
        effects::return_each_target_to_hand,
        "When you do, return up to X target cards from your graveyard to your hand, where X is the number of opponents who have three or more poison counters.",
    )
    .targets(&[targets::CARD_IN_YOUR_GRAVEYARD.between(0, TargetSpec::COUNTED)])
    .counted_by(corrupted_opponents)],
    ..oracle::GLISSAS_RETRIEVER
};
