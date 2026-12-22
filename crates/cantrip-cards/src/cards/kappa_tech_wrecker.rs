use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "You may remove a deathtouch counter from it. When you do, exile target artifact or enchantment that player controls." (CR
/// 118.12, 603.12): nothing is asked with no such counter to remove or once the creature has left the battlefield (CR 118.3), and
/// the reflexive trigger, about the player dealt the damage, exists only once the counter has been removed.
fn remove_a_deathtouch_counter_to_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, remove_counters(CounterKind::Deathtouch, 1), &PAY)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), item.subject);
    }
    Ok(())
}

static PAY: Question = Question::new(
    "RemoveACounter",
    "remove a deathtouch counter from this creature?",
    "When you do, exile target artifact or enchantment that player controls",
    "Remove a counter",
    "Keep it",
);

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Deathtouch as usize }>),
    abilities: &[
        ninjutsu::ninjutsu(mana("{1}{G}"), "Ninjutsu {1}{G}"),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            remove_a_deathtouch_counter_to_exile,
            "Whenever this creature deals combat damage to a player, you may remove a deathtouch counter from it. When you do, exile target artifact or enchantment that player controls.",
        ),
    ],
    delayed: &[delayed_trigger(effects::exile_first_target, "When you do, exile target artifact or enchantment that player controls.")
        .targets(&[target(targets::artifact_or_enchantment_that_player_controls)])],
    ..oracle::KAPPA_TECH_WRECKER
};
