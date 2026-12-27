use cantrip_api::*;
use cantrip_mechanics::{delayed, statics};
use cantrip_oracle as oracle;

/// "Cast this spell only during the declare blockers step" (CR 601.3).
fn during_blockers(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() == Step::DeclareBlockers
}

fn copy_each_attacker_to_block_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = g.item_asker(item, item.controller);
    let attackers: Vec<ObjectId> = g
        .state()
        .attackers
        .iter()
        .filter(|attacker| statics::attacks_you_or_your_planeswalker(g, &me, attacker.target))
        .map(|attacker| attacker.id)
        .collect();
    let copies: Vec<(Copiable, ObjectId)> = attackers.iter().map(|&attacker| (g.copiable_values(attacker), attacker)).collect();
    let tokens = g.create_token_copies_blocking(&copies, item.controller)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

/// Cast only during the declare blockers step (CR 601.3). Every creature attacking its controller or a planeswalker they control is copied, all
/// at once, and each token enters blocking the creature it copies (CR 509.4), whatever could or couldn't block it; one that is no
/// creature enters blocking nothing. Every token made is exiled at end of combat.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], copy_each_attacker_to_block_it),
    cast_only_if: Some(during_blockers),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those tokens at end of combat.")],
    ..oracle::MIRROR_MATCH
};
