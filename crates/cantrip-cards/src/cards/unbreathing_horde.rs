use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, prevention, subtype_cards_in_graveyard};
use cantrip_oracle as oracle;

/// Counted as it enters (CR 614.12), before it is on the battlefield: the Zombies already there are the "other" ones, and one that
/// enters from its controller's graveyard counts itself among the cards there (its ruling).
fn enters_with_counters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let zombie = g.words(entering.object).subtype(Subtype::Zombie);
    let you = entering.controller;
    let zombies = permanents_with_subtype_you_control(g, you, zombie) + subtype_cards_in_graveyard(g, you, zombie);
    entering.counters[CounterKind::PlusOne as usize] += zombies as i32;
    Ok(())
}

/// One counter for each time damage is prevented, however much there was and however many sources dealt it (its ruling).
fn remove_a_counter(_: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    vec![Together::RemoveCounters { from: asker.source, kind: CounterKind::PlusOne, count: 1 }]
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_counters),
    preventions: &[PreventionDef {
        hint: "prevents the damage, and removes a +1/+1 counter from it",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(remove_a_counter),
    }],
    ..oracle::UNBREATHING_HORDE
};
