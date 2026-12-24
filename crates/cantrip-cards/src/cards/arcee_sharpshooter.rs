use cantrip_api::*;
use cantrip_mechanics::{convert, living_metal::LIVING_METAL, more_than_meets_the_eye, targets};
use cantrip_oracle as oracle;

/// "It deals that much damage to target creature. Convert Arcee": as much as counters were removed to pay the cost (CR 608.2h).
fn damage_and_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), item.x);
    convert::convert_self(g, item)
}

/// "Whenever you cast a spell that targets one or more creatures or Vehicles you control, put that many ..." (CR 603.2, 115.1): how many
/// it targeted as it was cast is the trigger's data, each once however many slots it filled.
fn you_cast_a_spell_that_targets_yours(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    let yours = targets::permanents_targeted_as_cast(q, *spell).into_iter().filter(|&id| targets::creature_or_vehicle(q, id) && q.controller(id) == me.controller).count();
    (yours > 0).then_some(Fired { subject: Target::None, data: [yours as u32, 0] })
}

fn counters_and_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, item.data[0] as i32);
    convert::convert_self(g, item)
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_yours),
        counters_and_convert,
        "Whenever you cast a spell that targets one or more creatures or Vehicles you control, put that many +1/+1 counters on Arcee. Convert Arcee.",
    )],
    ..oracle::ARCEE_ACROBATIC_COUPE
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{R}{W}"), "More Than Meets the Eye {R}{W} (You may cast this card converted for {R}{W}.)")],
    abilities: &[ability(
        cost("{1}").and(remove_one_or_more_counters(CounterKind::PlusOne)),
        damage_and_convert,
        "{1}, Remove one or more +1/+1 counters from Arcee: It deals that much damage to target creature. Convert Arcee.",
    )
    .targets(&[targets::CREATURE])],
    back: Some(&BACK),
    ..oracle::ARCEE_SHARPSHOOTER
};
