use cantrip_api::*;
use cantrip_mechanics::{lands, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target card in an opponent's graveyard other than a basic land card": a nonbasic land card is one, and so is a basic card
/// that isn't a land.
fn card_in_an_opponents_graveyard_but_not_a_basic_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_AN_OPPONENTS_GRAVEYARD.filter)(q, asker, t) && t.object().is_some_and(|card| !lands::is_basic_land_card(q, card))
}

/// "Exile target card ... Search that player's graveyard, hand, and library for any number of cards with the same name as that card and
/// exile them. Then that player shuffles. For as long as you control Kotose, you may play one of the exiled cards, and you may spend
/// mana as though it were mana of any color to cast it" (CR 701.23, 601.3, 305.1, 609.4b). The exiled cards are the target and the ones
/// found: what came into their owner's exile zone meanwhile. Which one is played is not chosen here: all of them may be played until
/// one has been, which uses the permission up. It is about these cards alone, so they are linked to the first of them, a key no
/// other time this ability resolves shares. It lasts while this ability's controller controls Kotose (CR 611.2b), and never begins if
/// they no longer do. Nothing happens if the target is gone (CR 608.2b).
fn exile_the_cards_of_that_name_and_may_play_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let names = library::object_names(g, card);
    let owner = g.obj(card).owner;
    let before = g.state().zone(Zone::exile(owner)).to_vec();
    g.exile(card);
    g.end_sentence();
    library::exile_any_number_named_from_graveyard_hand_and_library(g, item.controller, owner, item.object, &names)?;
    g.end_sentence();
    let exiled: Vec<ObjectId> = g.state().zone(Zone::exile(owner)).iter().copied().filter(|c| !before.contains(c)).collect();
    let Some(&first) = exiled.first() else { return Ok(()) };
    let those_cards = Linked { object: first, ..g.linked(item) };
    g.link_exiled(&exiled, those_cards);
    let grant = PlayGrant { lands: true, any_color: true, expiry: Expiry::WhileControls(item.object), ..PlayGrant::CAST };
    g.allow_play_exiled_with(those_cards, item.controller, grant, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_the_cards_of_that_name_and_may_play_one,
        "When Kotose enters, exile target card other than a basic land card from an opponent's graveyard. Search that player's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles. For as long as you control Kotose, you may play one of the exiled cards, and you may spend mana as though it were mana of any color to cast it.",
    )
    .targets(&[target(card_in_an_opponents_graveyard_but_not_a_basic_land)])],
    ..oracle::KOTOSE_THE_SILENT_SPIDER
};
