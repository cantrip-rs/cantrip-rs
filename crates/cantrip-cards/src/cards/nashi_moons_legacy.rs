use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Legendary or Rat card from your graveyard" (CR 115.1, 205.4a, 205.3m): the Rat a word of this creature's text (CR 612.2).
fn legendary_or_rat_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(card) if {
            let chars = q.chars(card);
            chars.supertypes.legendary || chars.has_subtype(q.words(asker.source).subtype(Subtype::Rat))
        })
}

/// "Exile up to one target legendary or Rat card from your graveyard and copy it. You may cast the copy." (CR 701.13a, 707.12, 608.2g):
/// the card is copied in exile, where it stays, and the copy cast as this resolves, its costs paid, or not at all. A copy of a permanent
/// spell becomes a token (CR 707.10f). A land card's copy cannot be cast, and ceases to exist (CR 707.10a).
fn exile_it_and_may_cast_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    copy::may_cast_a_copy_paying_costs(g, item.controller, exiled)?;
    Ok(())
}

/// Menace is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<1>("Ward {1}"),
        triggered(
            triggers::THIS_ATTACKS,
            exile_it_and_may_cast_a_copy,
            "Whenever Nashi attacks, exile up to one target legendary or Rat card from your graveyard and copy it. You may cast the copy. (You still pay its costs. A copy of a permanent spell becomes a token.)",
        )
        .targets(&[target(legendary_or_rat_card_in_your_graveyard).optional()]),
    ],
    ..oracle::NASHI_MOONS_LEGACY
};
