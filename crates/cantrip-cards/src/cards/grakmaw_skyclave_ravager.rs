use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control dies, if it had a +1/+1 counter on it" (CR 700.4, 603.10a): the creature you control with
/// a +1/+1 counter as it last was, but not Grakmaw itself, which is "another" creature.
fn another_creature_with_a_plus_one_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if *old == me.source => None,
        _ => triggers::creature_you_control_with_a_plus_one_counter_dies(q, me, event),
    }
}

/// "When Grakmaw dies, create an X/X black and green Hydra creature token, where X is the number of +1/+1 counters on Grakmaw." The
/// counters are read as Grakmaw last was on the battlefield (CR 608.2h, 400.7).
fn hydra_for_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create_sized(g, item.object, item.controller, &HYDRA, (x, x), 1)?;
    Ok(())
}

/// The X/X black and green Hydra creature token (CR 111.1), 0/0 as defined; its size is given as it is made with `create_sized`.
static HYDRA: CardDef = CardDef {
    // Black (bit 2) and green (bit 4).
    colors: Some(ColorSet(0b10100)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Hydra)
};

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_with_a_plus_one_counter_dies),
            effects::plus_one_counter_on_this,
            "Whenever another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on Grakmaw.",
        ),
        triggered(
            triggers::THIS_DIES,
            hydra_for_its_counters,
            "When Grakmaw dies, create an X/X black and green Hydra creature token, where X is the number of +1/+1 counters on Grakmaw.",
        ),
    ],
    ..oracle::GRAKMAW_SKYCLAVE_RAVAGER
};

pub static EXTRA: &[&CardDef] = &[&HYDRA];
