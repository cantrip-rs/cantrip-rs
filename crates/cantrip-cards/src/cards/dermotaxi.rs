use cantrip_api::*;
use cantrip_mechanics::{choose, graveyards, select, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "As this Vehicle enters, exile a creature card from a graveyard" (CR 614.1c, 607.2a): a replacement effect, not a trigger, so
/// no player can respond to it; any player's graveyard, and with no creature card in one nothing is exiled. The card is linked
/// to the permanent this becomes.
fn as_enters_exile_a_creature_card(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let cards = graveyards::creature_cards_in_graveyards(g).collect();
    let chosen = choose::select(g, entering.controller, entering.object, Purpose::Exile, cards, select::creature_cards(select::exactly(1)))?;
    let by = g.linked_to(&g.enters_asker(entering, entering.controller));
    g.exile_with(&chosen, by, false);
    Ok(())
}

/// "Until end of turn, this Vehicle becomes a copy of the exiled card, except it's a Vehicle artifact in addition to its other
/// types" (CR 707.2, 707.9a, 611.2a): the exiled card's copiable values with those types added. With no card exiled it does
/// nothing (the 2021-06-18 ruling).
fn become_a_copy_of_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&card) = g.exiled_with(g.linked(item)).first() else { return Ok(()) };
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    let copied = g.copiable_values(card);
    let values = copied.with_type(CardType::Artifact).with_subtype(vehicle);
    instruction(g, |g| g.become_copy(item.object, item.object, copied, values, Duration::EndOfTurn));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(as_enters_exile_a_creature_card),
    abilities: &[ability(
        tap_untapped(2, untapped_creature_you_control),
        become_a_copy_of_the_exiled_card,
        "Tap two untapped creatures you control: Until end of turn, this Vehicle becomes a copy of the exiled card, except it's a Vehicle artifact in addition to its other types.",
    )],
    ..oracle::DERMOTAXI
};
