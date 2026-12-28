use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Exile target creature card from your graveyard. Create a tapped and attacking token that's a copy of that card, except
/// it's a 3/3 black Wraith with menace." (CR 701.13a, 707.2, 508.4): the exceptions are copiable values of the token (CR
/// 707.9b). Wraith replaces the card's other creature types and its other subtypes (the 2023-06-16 ruling); its card types
/// stay. The words are read through Sauron's text (CR 612.2).
fn raise_a_wraith(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    g.end_sentence();
    let words = g.words(item.object);
    let wraith = SubtypeSet::of(&[words.subtype(Subtype::Wraith)]);
    let printed = g.copiable_values(exiled);
    let card = g.card(printed.card);
    // The card types stay, those printed: Grist's token is no creature (CR 707.2). "Other subtypes" (an Equipment's, a Food's)
    // go only with the card types stated again; without any, each face of a double-faced card keeps its own (CR 707.8a).
    let only_creature_types = copiable_subtypes(card, Some(&printed)).minus(SubtypeSet::CREATURE_TYPES).is_empty();
    let typed = if only_creature_types { printed.creature_typed(wraith) } else { printed.typed(copiable_types(card, Some(&printed)), wraith) };
    let values = typed
        .colored(words.colors(ColorSet::of(Color::Black)))
        .sized(3, 3)
        .with_keyword(Keyword::Menace);
    let tokens = g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

/// "Exile that token unless Sauron is your Ring-bearer" (CR 701.54e), asked as this resolves (the 2023-06-16 ruling). A
/// Sauron that left the battlefield is another object, and never "Sauron" again (CR 400.7).
fn exile_unless_ring_bearer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.ring_bearer(item.controller) != Some(item.object) {
        let tokens = g.event_objects(item).to_vec();
        g.exile_all(&tokens);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        raise_a_wraith,
        "Whenever Sauron attacks, exile target creature card from your graveyard. Create a tapped and attacking token that's a copy of that card, except it's a 3/3 black Wraith with menace. At the beginning of the next end step, exile that token unless Sauron is your Ring-bearer.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(exile_unless_ring_bearer, "Exile that token unless Sauron is your Ring-bearer.")],
    ..oracle::SAURON_THE_NECROMANCER
};
