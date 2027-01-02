use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by one or more black creatures" (CR 509.3e).
fn blocks_or_becomes_blocked_by_black(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let black = q.words(asker.source).color(Color::Black);
    triggers::blocks_or_becomes_blocked_by_one_or_more(q, asker.source, event, |other| other.colors.has(black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_black),
        effects::pump_self::<2, 0>,
        "Whenever this creature blocks or becomes blocked by one or more black creatures, this creature gets +2/+0 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::SERRA_INQUISITORS
};
