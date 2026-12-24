use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever a -1/-1 counter is put on a creature" (CR 122.6, 603.2, 603.10): a -1/-1 counter put by anyone on any creature, one
/// that enters with them included (the 2008-05-01 rulings), the creature read as it was immediately after they were put - the
/// event's `types`, which a card in another zone has none of (CR 109.2). Its trigger event is a single counter, so it triggers once
/// for each one (CR 603.2c, `Trigger::each_counter`).
fn minus_one_counter_put_on_a_creature(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { kind: CounterKind::MinusOne, types, .. } if types.has(CardType::Creature) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, minus_one_counter_put_on_a_creature).each_counter(),
        tokens::may_create_an_elf_warrior,
        "Whenever a -1/-1 counter is put on a creature, you may create a 1/1 green Elf Warrior creature token.",
    )],
    ..oracle::FLOURISHING_DEFENSES
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
