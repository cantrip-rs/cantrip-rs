use cantrip_api::*;
use cantrip_mechanics::modified::is_modified;
use cantrip_oracle as oracle;

/// "Whenever one or more modified creatures you control attack" (CR 508.1m, 700.9): one declaration by the controller in which a
/// creature the controller controls is both attacking and modified (a counter, an Equipment, or an Aura the controller controls).
/// The attackers are judged as declared (`q.state().attackers`, already set when the declaration is recorded); a modification
/// does not change by attacking, so no history is needed here. "Triggers only once each turn" is `triggers_each_turn(1)`.
fn one_or_more_modified_creatures_you_control_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. }
            if q.state().attackers.iter().any(|a| q.controller(a.id) == me.controller && is_modified(q, a.id)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Untap all modified creatures you control. After this phase, there is an additional combat phase" (CR 701.26b, 500.8, 700.9): every
/// creature the ability's controller controls that is modified, as this resolves, untapped together, whether or not it is attacking.
/// The added combat phase follows this one directly, as in the shared `untap_attackers_and_add_a_combat_phase`.
fn untap_modified_creatures_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let modified: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && is_modified(g, id)).collect();
    g.untap_together(&modified);
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, one_or_more_modified_creatures_you_control_attack),
        untap_modified_creatures_and_add_a_combat_phase,
        "Whenever one or more modified creatures you control attack, untap all modified creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::AKKI_BATTLE_SQUAD
};
