use cantrip_api::*;
use cantrip_mechanics::{casualty, effects, targets};
use cantrip_oracle as oracle;

/// "The owner of target nonenchantment permanent shuffles it into their library, then exiles the top card of their library. If it's
/// a land card, they put it onto the battlefield. Otherwise, they may cast it without paying its mana cost." (CR 701.24a, 406.1,
/// 110.2a, 118.9). The permanent goes to its owner's library whoever controls it (CR 400.3), and the owner's library is shuffled
/// before the card is exiled (CR 701.24a). A card that is not a land and can't be cast free (no legal target for an Aura) stays
/// exiled. An illegal target makes the spell do nothing (CR 608.2b).
fn shuffle_then_exile_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    let Some(top) = g.state().library_top(owner) else { return Ok(()) };
    let exiled = g.exile(top);
    if g.chars(exiled).is(CardType::Land) {
        g.put_onto_battlefield_by(exiled, owner, false, owner)?;
    } else {
        effects::may_cast_without_paying(g, owner, exiled)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONENCHANTMENT_PERMANENT], shuffle_then_exile_top),
    optional_cost: Some(casualty::optional::<2>()),
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    abilities: &[casualty::trigger("Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::AUDACIOUS_SWAP
};
