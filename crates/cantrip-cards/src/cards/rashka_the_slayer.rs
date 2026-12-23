use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever Rashka blocks one or more black creatures" (CR 509.3e, 603.2c): one of the blocks Rashka was declared to make is of a
/// black creature. The color is read through Rashka's own words (CR 612). Blocks declared together are one batch, so the
/// ability, `once_per_batch`, triggers once however many of the creatures are black (the ruling).
fn this_blocks_a_black_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. }
            if *blocker == asker.source && q.chars(*attacker).colors.has(q.words(asker.source).color(Color::Black)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, this_blocks_a_black_creature),
        effects::this_gets::<1, 2>,
        "Whenever Rashka blocks one or more black creatures, Rashka gets +1/+2 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::RASHKA_THE_SLAYER
};
