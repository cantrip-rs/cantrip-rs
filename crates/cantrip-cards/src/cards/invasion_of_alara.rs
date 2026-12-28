use cantrip_api::*;
use cantrip_mechanics::{choose, counters, destroy_target, effects, hand, library, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile two nonland cards with mana value 4 or less. You may cast one of
/// those two cards without paying its mana cost. Put one of them into your hand. Then put the other cards exiled this way on the
/// bottom of your library in a random order." (CR 608.2c, 608.2g, 118.9, 401.4)
///
/// "The other cards" are those that are not the two: with neither cast, the one not put into the hand stays in exile (its
/// ruling). A library that runs out first leaves one of them or none (CR 609.3), the one being castable or put into the hand.
fn exile_two_cast_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut exiled = Vec::new();
    let mut two = Vec::new();
    for _ in 0..2 {
        let (cards, found) = library::exile_until_nonland(g, you, None, &|q, card| q.mana_value(card) <= 4);
        exiled.extend(cards);
        two.extend(found);
    }
    g.end_sentence();
    choose::cast_up_to_free(g, you, item.object, &two, 1)?;
    g.end_sentence();
    let left: Vec<ObjectId> = two.iter().copied().filter(|&card| g.obj(card).became.is_none()).collect();
    let taken = choose::select(g, you, item.object, Purpose::PutIntoHand, left, select::cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&taken);
    g.end_sentence();
    exiled.retain(|card| !two.contains(card));
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

/// "Target player draws two cards. You may put an artifact card from your hand onto the battlefield. Create a token that's a
/// copy of a permanent you control. Distribute three +1/+1 counters among one, two, or three creatures you control. Destroy
/// target permanent an opponent controls." (CR 608.2c-d): in order, the copied permanent and the creatures being chosen, not
/// targeted, as each sentence is carried out, so the artifact just put in may be copied and the copy given counters.
fn maelstrom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::target_player_draws(g, item, 0, 2);
    hand::may_put_onto_battlefield(g, you, item.object, |chars| chars.is(CardType::Artifact))?;
    g.end_sentence();
    let permanents = g.permanents_of(you);
    let rule = select::cards(select::as_many_as_can(1)).called("permanent you control");
    if let Some(&permanent) = choose::select(g, you, item.object, Purpose::CopyWhich, permanents, rule)?.first() {
        g.create_token_copies(permanent, you, 1)?;
    }
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    // "Among one, two, or three creatures": not none, so every counter is put (`choose_shares`).
    let puts = counters::choose_shares(g, you, item.object, &creatures, CounterKind::PlusOne, 3)?;
    g.add_counters_together(&puts);
    g.end_sentence();
    destroy_target(g, item, 1);
    Ok(())
}

pub static BACK: CardDef =
    CardDef { spell: spell(&[targets::PLAYER, targets::PERMANENT_AN_OPPONENT_CONTROLS], maelstrom), ..oracle::AWAKEN_THE_MAELSTROM };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_two_cast_one,
        "When this Siege enters, exile cards from the top of your library until you exile two nonland cards with mana value 4 or less. You may cast one of those two cards without paying its mana cost. Put one of them into your hand. Then put the other cards exiled this way on the bottom of your library in a random order.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ALARA
};
