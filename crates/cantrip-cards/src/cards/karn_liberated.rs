use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "+4: Target player exiles a card from their hand": the card is exiled with Karn (CR 607.2a), for his last ability.
fn a_card_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, hand, select::cards(select::exactly(1)))?;
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

/// "−14: Restart the game, leaving in exile all non-Aura permanent cards exiled with Karn. Then put those cards onto the battlefield
/// under your control." The second sentence is what is left of the ability just before the new game's first turn (CR 728.4), when
/// what is exiled with him is what was left there.
fn restart(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut cards = g.exiled_with(g.linked(item));
    if g.stage() == 0 {
        cards.retain(|&card| {
            let chars = g.chars(card);
            targets::is_permanent_card(&chars) && !chars.has_subtype(Subtype::Aura)
        });
        return Err(g.restart_then(1, &cards));
    }
    let cards: Vec<_> = cards.into_iter().map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(4), a_card_from_hand, "+4: Target player exiles a card from their hand.").targets(&[targets::PLAYER]),
        ability(loyalty(-3), effects::exile_first_target_with_this, "\u{2212}3: Exile target permanent.").targets(&[targets::PERMANENT]),
        ability(
            loyalty(-14),
            restart,
            "\u{2212}14: Restart the game, leaving in exile all non-Aura permanent cards exiled with Karn. Then put those cards onto the battlefield under your control.",
        ),
    ],
    ..oracle::KARN_LIBERATED
};
