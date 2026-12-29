use cantrip_api::*;
use cantrip_mechanics::{effects, modified, tokens, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "Whenever an Aura or Equipment you control enters" (CR 603.6a): a permanent with either subtype under your control as it
/// entered, one trigger for each (CR 603.2c).
fn an_aura_or_equipment_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && (q.chars(*new).has_subtype(Subtype::Aura) || q.chars(*new).has_subtype(Subtype::Equipment)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Create a 2/2 red Spirit creature token with menace." (CR 111.1)
fn create_a_red_menace_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RED_MENACE_SPIRIT, 1)?;
    Ok(())
}

/// "Put a +1/+1 counter on each modified creature you control." (CR 700.9, 122.1): those modified as the ability resolves, at once.
fn counter_on_each_modified_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let modified: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && modified::is_modified(g, id))
        .collect();
    effects::counters_on_each(g, &modified, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_aura_or_equipment_you_control_enters),
            create_a_red_menace_spirit,
            "Whenever an Aura or Equipment you control enters, create a 2/2 red Spirit creature token with menace.",
        ),
        triggered(
            YOUR_END_STEP,
            counter_on_each_modified_creature_you_control,
            "At the beginning of your end step, put a +1/+1 counter on each modified creature you control.",
        ),
    ],
    ..oracle::CHISHIRO_THE_SHATTERED_BLADE
};

pub static EXTRA: &[&CardDef] = &[&tokens::RED_MENACE_SPIRIT];
