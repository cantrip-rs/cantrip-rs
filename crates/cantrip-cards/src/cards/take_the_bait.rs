use cantrip_api::*;
use cantrip_mechanics::{combat, goad, prevention, statics};
use cantrip_oracle as oracle;

/// "Cast this spell only during combat on an opponent's turn" (CR 601.3, 506.1).
fn during_combat_on_an_opponents_turn(q: &dyn Query, asker: &Asker) -> bool {
    combat::during_combat(q) && q.state().opponents(asker.controller).any(|p| p == q.state().turn.active)
}

/// Combat damage that would be dealt to the effect's controller or a planeswalker they control as it would be dealt (CR 615.1): the
/// effect changes no object, so a planeswalker that comes under their control later in the turn is one too (CR 611.2c).
fn combat_damage_to_you_and_your_planeswalkers(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && statics::attacks_you_or_your_planeswalker(q, asker, d.target)
}

/// "Untap all attacking creatures and goad them" (CR 701.26b, 701.15a): they stay in combat (CR 506.4). "After this phase, there is an
/// additional combat phase" (CR 500.8) follows this one directly, with no main phase between.
fn take_the_bait(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    let attacking: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    g.untap_together(&attacking);
    goad::goad_each(g, item, &attacking);
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cast_only_if: Some(during_combat_on_an_opponents_turn),
    spell: spell(&[], take_the_bait),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage to you and planeswalkers you control",
        applies: combat_damage_to_you_and_your_planeswalkers,
        text: "Prevent all combat damage that would be dealt to you and planeswalkers you control this turn.",
        ..prevention::COMBAT_DAMAGE
    }],
    ..oracle::TAKE_THE_BAIT
};
