use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, history, statics, triggers};
use cantrip_oracle as oracle;

/// "You may activate abilities of other creatures you control as though those creatures had haste" (CR 302.6): any creature of yours
/// but Dynaheir. They don't have haste (the ruling).
fn another_creature_you_control(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    creature != asker.source && statics::creature_you_control(q, asker, creature)
}

/// "When you next activate an ability that isn't a mana ability ... by spending four or more mana to activate it" (CR 601.2h by way of
/// 602.2b, 605.1a, 603.2): the mana spent on this activation, whatever its cost says, about the ability on the stack.
fn you_spend_four_or_more_mana_to_activate_a_nonmana_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (source, player, def) = triggers::activation(q, event)?;
    if player != me.controller || def.is_mana_ability() {
        return None;
    }
    // A trigger event is asked with the history before it, which ends with what this activation cost.
    let activated = q.history().all().len();
    let spent: u32 = history::mana_spent_activating(q, activated, source).iter().map(|&(_, amount, _)| amount).sum();
    if spent >= 4 { Fired::about(triggers::activated_ability_on_stack(q, event)?) } else { None }
}

pub static CARD: CardDef = CardDef {
    activate_as_though_haste: &[another_creature_you_control],
    abilities: &[ability(
        TAP,
        delayed::watch_for_the_next::<0>,
        "{T}: When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it, copy that ability. You may choose new targets for the copy.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_spend_four_or_more_mana_to_activate_a_nonmana_ability),
        copy::copy_the_activated_ability,
        "When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it, copy that ability. You may choose new targets for the copy.",
    )],
    ..oracle::DYNAHEIR_INVOKER_ADEPT
};
