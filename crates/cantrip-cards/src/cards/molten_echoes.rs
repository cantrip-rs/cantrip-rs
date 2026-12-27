use cantrip_api::*;
use cantrip_mechanics::{chosen_type, copy, delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control of the chosen type enters" (CR 603.6a, 607.2d): the type chosen for this ability as the
/// enchantment entered, judged on the creature as it entered.
fn nontoken_creature_you_control_of_the_chosen_type_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::nontoken_you_control_enters::<{ CardType::Creature as u8 }>(q, me, event)?;
    let chosen = q.state().chosen_subtype(q.linked_to(me))?;
    matches!(fired.subject, Target::Object(id) if q.chars(id).has_subtype(chosen)).then_some(fired)
}

/// "Create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step" (CR 608.2h).
fn echo(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let values = g.copiable_values(creature);
    copy::create_token_copy_with_haste_exiled_at_end_step(g, item, values, 0)
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_of_the_chosen_type_enters),
        echo,
        "Whenever a nontoken creature you control of the chosen type enters, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::MOLTEN_ECHOES
};
