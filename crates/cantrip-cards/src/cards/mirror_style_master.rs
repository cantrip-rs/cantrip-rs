use cantrip_api::*;
use cantrip_mechanics::combat::choose_attack_target;
use cantrip_mechanics::modified::is_modified;
use cantrip_mechanics::{backup, delayed, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed attack trigger below it, until
/// end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[], Some(0))
}

/// "For each attacking modified creature you control, create a tapped and attacking token that's a copy of that creature. Exile
/// those tokens at end of combat" (CR 700.9, 707.2, 508.4, 603.7): which creatures is judged as the ability resolves (CR
/// 608.2h). The controller chooses what each token attacks before any is made, all of them enter together, and the delayed
/// ability names exactly the tokens made (CR 603.7c).
fn copy_the_modified_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let modified: Vec<ObjectId> =
        g.permanents_of(you).into_iter().filter(|&c| g.chars(c).is(CardType::Creature) && g.is_attacking(c) && is_modified(g, c)).collect();
    let others = g.enter_attacking_targets(you);
    let mut copies: Vec<(Copiable, EntersAttacking)> = Vec::new();
    for creature in modified {
        if let Some(defender) = choose_attack_target(g, you, item.object)? {
            copies.push((g.copiable_values(creature), EntersAttacking { defender, others: others.clone() }));
        }
    }
    if copies.is_empty() {
        return Ok(());
    }
    let tokens = g.create_token_copies_attacking_each(&copies, you, true)?;
    if !tokens.is_empty() {
        g.delayed_trigger_about(
            DelayedWhen::Step { step: Step::EndOfCombat, on_turn_of: None },
            item.object,
            you,
            AbilityRef::delayed(item.ability.card, 1),
            &tokens,
        );
    }
    Ok(())
}

/// Printed on the card and granted to another creature by backup as its first delayed ability (CR 702.165a).
const ATTACK: AbilityDef = triggered(
    triggers::THIS_ATTACKS,
    copy_the_modified_attackers,
    "Whenever this creature attacks, for each attacking modified creature you control, create a tapped and attacking token that's a copy of that creature. Exile those tokens at end of combat.",
);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup), ATTACK],
    delayed: &[ATTACK, delayed_trigger(delayed::exile_subject, "Exile those tokens at end of combat.")],
    ..oracle::MIRROR_STYLE_MASTER
};
