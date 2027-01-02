use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may, gain_life};
use cantrip_mechanics::{select, targets, triggers};
use cantrip_oracle as oracle;

const GAIN: Question = Question::new(
    "GainLifeForCreatureCards",
    "gain life for each creature card in your graveyard?",
    "Exile this card from your graveyard if you do",
    "Gain life",
    "Don't",
);

/// "You may sacrifice another creature. When you do, destroy target nonland permanent" (CR 701.21a, 603.12): the creature is chosen
/// as the triggered ability resolves and may be declined; the reflexive trigger is created only if one was actually sacrificed, and
/// chooses its target then (as Ruthless Lawbringer does).
fn sacrifice_to_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(g.card_id(&CARD), 0), Target::None);
    }
    Ok(())
}

/// "When this creature dies, you may gain 1 life for each creature card in your graveyard. If you do, exile this card from your
/// graveyard" (CR 603.10a, 118.12): the creature cards are counted as the trigger resolves, this card among them if it is still
/// there. With none, they may still gain 0 life and exile a card that is no creature card, as a Mirage Mirror that died as a copy:
/// "if you do" looks at the choice, not at what came of it (CR 118.12), and nothing is asked only when there is no card to exile
/// either. A player who can't gain life can't choose to (CR 119.7, 608.2d). A Spider that died under another player's control is
/// in its owner's graveyard, not "your graveyard", and stays there.
fn dies_gain_life_then_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let n = cantrip_mechanics::creature_cards_in_graveyard(g, you) as i32;
    let there: Vec<ObjectId> = g.found_all_after_move(item.object).into_iter().filter(|&card| g.obj(card).zone == Zone::graveyard(you)).collect();
    if (n > 0 || !there.is_empty()) && g.can_gain_life(you) && ask_may(g, you, item.object, Purpose::Ask(&GAIN))? {
        gain_life(g, item, n)?;
        g.end_sentence();
        g.exile_all(&there);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, sacrifice_to_destroy, "When this creature enters, you may sacrifice another creature. When you do, destroy target nonland permanent."),
        triggered(
            triggers::THIS_DIES,
            dies_gain_life_then_exile,
            "When this creature dies, you may gain 1 life for each creature card in your graveyard. If you do, exile this card from your graveyard.",
        ),
    ],
    delayed: &[delayed_trigger(effects::destroy_first_target, "When you do, destroy target nonland permanent.").targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::SKYFISHER_SPIDER
};
