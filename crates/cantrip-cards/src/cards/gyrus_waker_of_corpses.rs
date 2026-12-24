use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

const EXILE: Question = Question::new(
    "ExileLesserPowerCreatureCard",
    "exile the target creature card with lesser power from your graveyard?",
    "If you do, create a token that's a copy of that card that's tapped and attacking. Exile it at end of combat",
    "Exile it",
    "Don't exile it",
);

/// "Target creature card with lesser power from your graveyard" (CR 115.1, 608.2b): a creature card of yours in the graveyard
/// other than this (it is not there) with less power than Gyrus. Gyrus's power is read as the target is chosen and again as the
/// ability resolves, as it last was if it has left the battlefield (`power_or_last_known`).
fn lesser_power_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ANOTHER_CREATURE_CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::power_or_last_known(q, id) < targets::power_or_last_known(q, asker.source))
}

/// "You may exile target creature card with lesser power from your graveyard. If you do, create a token that's a copy of that card
/// and that's tapped and attacking. Exile the token at end of combat" (CR 508.4, 707.2, 603.7c): the card's copiable values are
/// read before it is exiled; the token was never declared an attacker (CR 508.4), and its controller chooses what it attacks.
/// Nothing if the card did not reach exile (CR 608.2c).
fn exile_and_copy_it_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE))? {
        return Ok(());
    }
    let values = g.copiable_values(card);
    if g.exile_all(&[card]).is_empty() {
        return Ok(());
    }
    let tokens = g.create_token_copies_attacking(values, you, 1, true, None)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counter_per_mana_spent),
    abilities: &[triggered(
        THIS_ATTACKS,
        exile_and_copy_it_attacking,
        "Whenever Gyrus attacks, you may exile target creature card with lesser power from your graveyard. If you do, create a token that's a copy of that card and that's tapped and attacking. Exile the token at end of combat.",
    )
    .targets(&[target(lesser_power_creature_card_in_your_graveyard)])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile the token at end of combat.")],
    ..oracle::GYRUS_WAKER_OF_CORPSES
};
