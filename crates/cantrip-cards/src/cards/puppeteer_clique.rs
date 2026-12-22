use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, persist, targets, triggers};
use cantrip_oracle as oracle;

/// "Put target creature card from an opponent's graveyard onto the battlefield under your control. It gains haste. At the beginning
/// of your next end step, exile it." (CR 611.2a, 603.7c): haste has no duration, so a creature taken on another player's turn still
/// has it on your turn. A card that did not get onto the battlefield is not exiled: the delayed ability only looks there.
fn put_it_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    effects::gain_haste(g, item.object, creature);
    g.end_sentence();
    delayed::at_your_next_end_step_about(g, item, 0, &[creature]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            put_it_onto_the_battlefield,
            "When this creature enters, put target creature card from an opponent's graveyard onto the battlefield under your control. It gains haste. At the beginning of your next end step, exile it.",
        )
        .targets(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "At the beginning of your next end step, exile it.")],
    ..oracle::PUPPETEER_CLIQUE
};
