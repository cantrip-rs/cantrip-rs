use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures" (CR 509.3e).
fn blocks_or_becomes_blocked_by_blue_or_black(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let words = q.words(asker.source);
    let (blue, black) = (words.color(Color::Blue), words.color(Color::Black));
    triggers::blocks_or_becomes_blocked_by_one_or_more(q, asker.source, event, |other| other.colors.has(blue) || other.colors.has(black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_blue_or_black),
        effects::pump_self::<3, 3>,
        "Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures, this creature gets +3/+3 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::AMPHIBIOUS_KAVU
};
