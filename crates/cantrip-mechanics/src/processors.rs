//! "You may put a card an opponent owns from exile into that player's graveyard. If you do, ..." (CR 406.4, 608.2d): the step
//! the Eldrazi Processors of Battle for Zendikar and Oath of the Gatewatch print.

use crate::library::{may_look_at_exiled, random_of};
use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;

/// What tells the piles of face-down exiled cards apart (CR 406.4): cards exiled at the same time by the same spell, ability,
/// or rule are one pile. Read from the card's arrival in exile: whose card it is, what put it there, and when.
fn pile(g: &dyn Game, card: ObjectId) -> (PlayerId, Option<(Cause, u32, Step)>) {
    let arrival = g.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).object(card).to(ZoneKind::Exile)).last();
    (g.obj(card).owner, arrival.map(|r| (r.cause, r.turn, r.step)))
}

/// "You may put a card an opponent owns from exile into that player's graveyard" for the ability's controller: any card in
/// exile an opponent owns, face up or face down, however it was exiled; no target. A face-down card the player may not look at
/// can't be chosen itself (CR 406.4): choosing one chooses its pile, and a card of that pile is taken at random. True if a
/// card was put there, for the "if you do". With no such card nobody is asked. Ruin Processor and Wasteland Strangler print it.
pub fn may_process_a_card(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let among = opponents_exiled_cards(g, item.controller);
    let chosen = crate::choose::cards(g, item.controller, item.object, Purpose::PutIntoGraveyard, among.clone(), 1, true)?;
    if chosen.is_empty() {
        return Ok(false);
    }
    let cards = cards_taken(g, item.controller, &among, &chosen);
    Ok(!g.put_into_graveyard(&cards).is_empty())
}

/// "You may put `count` cards your opponents own from exile into their owners' graveyards" for the ability's controller: that many
/// or none, of one opponent or of several, chosen as `may_process_a_card` lets one be chosen, and put there together. The player
/// says first whether to; with fewer than `count` such cards nobody is asked (CR 609.3: not a thing they can choose to do). True if
/// the cards were put there, for the "if you do". Blight Herder prints it with two.
pub fn may_process_cards(g: &mut dyn Game, item: &StackItem, count: u32) -> Result<bool, Suspend> {
    let among = opponents_exiled_cards(g, item.controller);
    if among.len() < count as usize || !crate::effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(false);
    }
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::PutIntoGraveyard, among.clone(), crate::select::cards(crate::select::exactly(count)))?;
    let cards = cards_taken(g, item.controller, &among, &chosen);
    Ok(!g.put_into_graveyard(&cards).is_empty())
}

/// Every card in exile an opponent of `you` owns, face up or face down.
fn opponents_exiled_cards(g: &dyn Game, you: PlayerId) -> Vec<ObjectId> {
    g.state().opponents(you).flat_map(|opponent| g.state().zone(Zone::exile(opponent)).iter().copied()).collect()
}

/// The cards `you` took by choosing `chosen` of `among` (CR 406.4): a card they may look at is that card; a face-down one they may
/// not is a card of its pile at random, never one already taken, so two chosen from one pile are two cards of it.
fn cards_taken(g: &mut dyn Game, you: PlayerId, among: &[ObjectId], chosen: &[ObjectId]) -> Vec<ObjectId> {
    let mut taken: Vec<ObjectId> = Vec::new();
    for &card in chosen {
        let card = if may_look_at_exiled(g, you, card) {
            card
        } else {
            let of = pile(g, card);
            let left: Vec<ObjectId> = among.iter().copied().filter(|c| !taken.contains(c) && !may_look_at_exiled(g, you, *c) && pile(g, *c) == of).collect();
            random_of(g, &left).unwrap_or(card)
        };
        taken.push(card);
    }
    taken
}

/// "Put a card an opponent owns from exile into that player's graveyard" as a cost (CR 118.3, 601.2h, 602.2b), the part's `n` the
/// number of cards: chosen as `may_process_a_card` lets the payer choose one, face up or face down, of one opponent or of several. A
/// face-down card the payer may not look at is taken as `cards_taken` takes it (CR 406.4), a card of its pile at random. With fewer
/// than `n` such cards in exile the cost can't be paid. Cryptic Cruiser, Oracle of Dust, Void Attendant and Processor Assault print it
/// with one card.
pub static PUT_OPPONENT_EXILED_CARD_INTO_GRAVEYARD: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::EXILE, Zones::GRAVEYARD).counting(),
    takes: |q, p| Take { from: q.state().opponents(p.payer()).flat_map(|o| q.state().zone(Zone::exile(o)).iter().copied()).collect(), rule: p.exactly(p.n), slots: Vec::new() },
    pay: |g, p, chosen| {
        let among = opponents_exiled_cards(g, p.payer());
        let cards = cards_taken(g, p.payer(), &among, chosen);
        Ok(Some(g.put_into_graveyard(&cards)))
    },
    words: |_, p| match p.n {
        1 => "Put a card an opponent owns from exile into that player's graveyard".into(),
        n => format!("Put {n} cards your opponents own from exile into their owners' graveyards"),
    },
    ..PayRule::NOTHING
};
