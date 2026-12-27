use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

fn exile_opposing_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let cards: Vec<ObjectId> = opponents.iter().flat_map(|&p| g.state().zone(Zone::graveyard(p)).to_vec()).collect();
    if !g.exile_with(&cards, g.linked(item), false).is_empty() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(g.card_id(&CARD), 0), Target::None);
    }
    Ok(())
}

fn copy_as_magicite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let values = copy::an_artifact_and_nothing_else(g, g.copiable_values(card), SubtypeSet::NONE);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

/// "Exile each opponent's graveyard" all at once, and "when you do" (CR 603.12) a reflexive trigger, which is what targets: up to one creature
/// card exiled this way, wherever it came from. The token is an artifact instead of the card types the card has, keeping only artifact
/// subtypes (CR 707.9b, 205.1a), and still has its power and toughness, which mean nothing for a noncreature (CR 208.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_opposing_graveyards),
    delayed: &[delayed_trigger(
        copy_as_magicite,
        "When you do, choose up to one target creature card exiled this way. Create a token that's a copy of that card, except it's an artifact and it loses all other card types.",
    )
    .targets(&[targets::CREATURE_CARD_EXILED_WITH_THIS.optional()])],
    ..oracle::ESPERS_TO_MAGICITE
};
