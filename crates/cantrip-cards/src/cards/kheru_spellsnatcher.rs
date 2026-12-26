use cantrip_api::*;
use cantrip_mechanics::{counter_into_exile, morph, targets, triggers};
use cantrip_oracle as oracle;

/// "Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard. You may cast that
/// card without paying its mana cost for as long as it remains exiled." (CR 701.6a, 614.1a, 118.9): the permission is the ability's
/// controller's and outlasts this creature; a spell that could not be countered gives none.
fn counter_exile_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(card) = counter_into_exile(g, spell) {
        g.allow_play(card, item.controller, PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::Never, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{U}{U}")), "Morph {4}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        counter_exile_and_may_cast_it,
        "When this creature is turned face up, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard. You may cast that card without paying its mana cost for as long as it remains exiled.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::KHERU_SPELLSNATCHER
};
