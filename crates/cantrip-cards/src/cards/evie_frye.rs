use cantrip_api::*;
use cantrip_mechanics::{effects, hand, partner_with, targets};
use cantrip_oracle as oracle;

/// "Draw a card, then discard a card. When you discard a creature card this way, ..." (CR 121.1, 701.9, 603.12): the reflexive ability
/// triggers if the card discarded is a creature card where it went; one a replacement put unrevealed into a hidden zone is not known to
/// be one (CR 701.9c).
fn loot_then_unblockable_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = effects::loot_discarding(g, item.controller, item.object)?;
    if discarded.iter().any(|&card| hand::discarded_chars(&*g, card).is_some_and(|c| c.is(CardType::Creature))) {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Jacob Frye", "Partner with Jacob Frye (When this creature enters, target player may put Jacob into their hand from their library, then shuffle.)"),
        ability(
            cost("{1}").and(TAP),
            loot_then_unblockable_for_a_creature,
            "{1}, {T}: Draw a card, then discard a card. When you discard a creature card this way, target creature you control can't be blocked this turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        effects::target_creature_cant_be_blocked_this_turn,
        "When you discard a creature card this way, target creature you control can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::EVIE_FRYE
};
