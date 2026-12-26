use cantrip_api::*;
use cantrip_mechanics::{flashback, top_of_library, zone_cast_from};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library. Until the end of your next turn, you may play those cards. If this spell was cast from a
/// graveyard, you may play cards this way without paying their mana costs" (CR 601.3, 118.9, 305.1): a permission for each of the three
/// that names no cost, and, cast from a graveyard by flashback or otherwise, a second one to cast them for nothing. Both stand, so each
/// card is cast for its mana cost, an alternative cost of its own or nothing, as its caster chooses (its ruling of 2019-08-23), and the
/// second reaches the cards by their link to this spell. It says nothing of lands: the first lets a land be played.
fn exile_three_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let with_this = g.linked(item);
    let play = PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    let top = top_of_library(g, you, 3);
    g.exile_with(&top, with_this, false);
    for card in g.exiled_with(with_this) {
        g.allow_play(card, you, play);
    }
    if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) {
        g.allow_play_exiled_with(with_this, you, PlayGrant { instead: Some(ManaCost::ZERO), lands: false, ..play }, false);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_three_to_play),
    ways: &[flashback::way(cost("{7}{R}"), "Flashback {7}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::IGNITE_THE_FUTURE
};
