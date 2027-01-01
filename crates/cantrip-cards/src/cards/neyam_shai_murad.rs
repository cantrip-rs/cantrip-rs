use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card from their graveyard" (CR 115.1, 110.4a): that of the player who was dealt the damage.
fn permanent_card_in_that_players_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_that_players_graveyard(q, asker, t) && matches!(t, Target::Object(id) if targets::is_permanent_card(&q.chars(id)))
}

const TRADE: Question = Question::new(
    "ReturnToHand",
    "have that player return the card to their hand?",
    "If you do, that player chooses a permanent card in your graveyard, then you put it onto the battlefield under your control",
    "Have them return it",
    "Don't",
);

/// "You may have that player return target permanent card from their graveyard to their hand. If you do, that player chooses a permanent
/// card in your graveyard, then you put it onto the battlefield under your control." (CR 608.2d, 110.2a): the other player makes the
/// choice, and must make one if there is a card to choose; it comes before the card is put there, so one that can't enter may be chosen.
fn rogue_trader(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TRADE))? {
        return Ok(());
    }
    g.return_to_hand(&[card]);
    g.end_sentence();
    let yours = g.state().graveyard_cards(item.controller).filter(|&card| targets::is_permanent_card(&g.chars(card))).collect();
    let chosen = choose::select_whether_or_not_it_can_enter(g, player, item.object, Purpose::PutOntoBattlefield, yours, select::CARD.called("permanent"))?;
    g.end_sentence();
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        rogue_trader,
        "Rogue Trader \u{2014} Whenever Neyam Shai Murad deals combat damage to a player, you may have that player return target permanent card from their graveyard to their hand. If you do, that player chooses a permanent card in your graveyard, then you put it onto the battlefield under your control.",
    )
    .targets(&[target(permanent_card_in_that_players_graveyard)])],
    ..oracle::NEYAM_SHAI_MURAD
};
