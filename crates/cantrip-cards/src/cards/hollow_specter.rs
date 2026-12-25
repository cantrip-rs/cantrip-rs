use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "HollowSpecterRevealAndDiscard",
    "pay {X}?",
    "If you do, that player reveals X cards from their hand and you choose one of them. That player discards that card.",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "you may pay {X}. If you do, that player reveals X cards from their hand and you choose one of them. That player discards that
/// card." (CR 107.3f, 118.12, 701.20a, 701.9a): the damaged player (the trigger's subject) reveals up to X cards of their choice
/// (their whole hand if it holds fewer), you choose one of the revealed cards, and that player discards it. X is chosen as the
/// cost is paid, 0 included, and declining does nothing; an empty hand reveals and discards nothing.
fn pay_x_reveal_and_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let revealed = choose::select(g, player, item.object, Purpose::Reveal, hand, Selection::new(select::as_many_as_can(x)))?;
    g.reveal(player, &revealed);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Discard, revealed, Selection::new(select::exactly(1)))?;
    g.discard_revealed(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        pay_x_reveal_and_discard,
        "Whenever this creature deals combat damage to a player, you may pay {X}. If you do, that player reveals X cards from their hand and you choose one of them. That player discards that card.",
    )],
    ..oracle::HOLLOW_SPECTER
};
