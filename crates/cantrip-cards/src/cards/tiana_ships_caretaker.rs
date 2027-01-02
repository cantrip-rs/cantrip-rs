use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an Aura or Equipment you control is put into a graveyard from the battlefield" (CR 603.6c, 603.10a, 700.4): an Aura or
/// Equipment you controlled as it left, looked back on as it last was on the battlefield. A token counts too; it ceases to exist in
/// the graveyard (CR 111.7), so the return finds nothing.
fn aura_or_equipment_you_control_put_into_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        q.chars(old).has_subtype(Subtype::Aura) || q.chars(old).has_subtype(Subtype::Equipment)
    })?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

/// "You may return that card to its owner's hand" (CR 603.7c, 400.3): asked in the end step, as the delayed ability resolves, whether or
/// not Tiana is still there (the rulings). A card that has left the graveyard is another object (CR 400.7) and is not asked about.
fn you_may_return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let still_there = g.event_objects(item).iter().any(|&card| is_live(g, card));
    if still_there && effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        delayed::return_carried_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, aura_or_equipment_you_control_put_into_graveyard),
        delayed::at_next_end_step_about_what_it_became::<0>,
        "Whenever an Aura or Equipment you control is put into a graveyard from the battlefield, you may return that card to its owner's hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(you_may_return_that_card, "You may return that card to its owner's hand.")],
    ..oracle::TIANA_SHIPS_CARETAKER
};
