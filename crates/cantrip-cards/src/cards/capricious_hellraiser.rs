use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if you have nine or more cards in your graveyard" (CR 601.2f, 118.7a): generic mana only,
/// judged as the cost is determined, for casting this spell only; the graveyard counted is the caster's, wherever the cards in it are.
fn costs_3_less_if_nine_or_more_cards_in_your_graveyard(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    if costed == Costed::Spell(source) && q.state().graveyard_cards(player).count() >= 9 {
        CostDelta::less(3)
    } else {
        CostDelta::NONE
    }
}

/// "Exile three cards at random from your graveyard" (CR 701.9b, 406.1): three different cards of the controller's graveyard, or all
/// of them when there are fewer, exiled together. Those that really reached exile.
fn exile_three_at_random_from_your_graveyard(g: &mut dyn Game, you: PlayerId) -> Vec<ObjectId> {
    let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for _ in 0..3 {
        let Some(card) = library::random_of(g, &graveyard) else { break };
        graveyard.retain(|&c| c != card);
        chosen.push(card);
    }
    let exiled = g.exile_all(&chosen);
    library::still_exiled(g, &exiled)
}

/// "When this creature enters, exile three cards at random from your graveyard. Choose a noncreature, nonland card from among them
/// and copy it. You may cast the copy without paying its mana cost" (CR 603.1, 707.12, 608.2g): the cards left together; the chosen
/// card is copied as it is in exile, and the copy is cast as the effect resolves or ceases to exist (CR 707.10a). With no noncreature,
/// nonland card among them, nothing is chosen and nothing is copied.
fn exile_three_at_random_and_copy_a_noncreature_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = exile_three_at_random_from_your_graveyard(g, you);
    let candidates: Vec<ObjectId> = exiled
        .iter()
        .copied()
        .filter(|&c| !g.chars(c).is(CardType::Creature) && !g.chars(c).is(CardType::Land))
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, candidates, select::cards(select::exactly(1)))?;
    if let Some(&card) = chosen.first() {
        copy::may_cast_a_copy_without_paying(g, you, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[costs_3_less_if_nine_or_more_cards_in_your_graveyard],
    abilities: &[triggered(
        THIS_ENTERS,
        exile_three_at_random_and_copy_a_noncreature_nonland,
        "When this creature enters, exile three cards at random from your graveyard. Choose a noncreature, nonland card from among them and copy it. You may cast the copy without paying its mana cost.",
    )],
    ..oracle::CAPRICIOUS_HELLRAISER
};
