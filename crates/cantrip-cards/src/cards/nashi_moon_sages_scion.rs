use cantrip_api::*;
use cantrip_mechanics::{library, ninjutsu, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Exile the top card of each player's library. Until end of turn, you may play one of those cards. If you cast a spell this way,
/// pay life equal to its mana value rather than paying its mana cost." (CR 601.3, 118.9, 119.4): which one is chosen by playing it,
/// so all of them may be played until one has been, a land under the usual rules for playing lands (CR 305.1). The permission is
/// about "those cards" alone, so they are linked to the first of them, a key no other time this ability resolves shares: cards an
/// earlier hit exiled are not among them, and each hit's permission is used up by its own play.
fn exile_each_top_card_and_play_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops = library::top_card_of_each_library(g);
    let exiled: Vec<ObjectId> = g.exile_all(&tops).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    let Some(&first) = exiled.first() else { return Ok(()) };
    let those_cards = Linked { object: first, ..g.linked(item) };
    g.link_exiled(&exiled, those_cards);
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, life_for_mana_value: true, ..PlayGrant::CAST };
    g.allow_play_exiled_with(those_cards, item.controller, grant, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(
            mana("{3}{B}"),
            "Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            exile_each_top_card_and_play_one,
            "Whenever Nashi deals combat damage to a player, exile the top card of each player's library. Until end of turn, you may play one of those cards. If you cast a spell this way, pay life equal to its mana value rather than paying its mana cost.",
        ),
    ],
    ..oracle::NASHI_MOON_SAGES_SCION
};
