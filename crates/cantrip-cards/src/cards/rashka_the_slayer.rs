use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Rashka blocks one or more black creatures" (CR 509.3e), once however many of them are black (the ruling of 2004-10-04).
fn this_blocks_black_creatures(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let black = q.words(asker.source).color(Color::Black);
    triggers::blocks_one_or_more(q, asker.source, event, |other| other.colors.has(black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, this_blocks_black_creatures),
        effects::this_gets::<1, 2>,
        "Whenever Rashka blocks one or more black creatures, Rashka gets +1/+2 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::RASHKA_THE_SLAYER
};
