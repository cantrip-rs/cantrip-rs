use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks or becomes blocked by one or more Orcs" (CR 509.3e).
fn blocks_or_becomes_blocked_by_orcs(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let orc = q.words(asker.source).subtype(Subtype::Orc);
    triggers::blocks_or_becomes_blocked_by_one_or_more(q, asker.source, event, |other| other.has_subtype(orc))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
                when_asked(EventMask::BLOCKS, blocks_or_becomes_blocked_by_orcs),
                effects::pump_self::<0, 2>,
                "Whenever this creature blocks or becomes blocked by one or more Orcs, this creature gets +0/+2 until end of turn.",
            )
            .once_per_batch(),
    ],
    ..oracle::DWARVEN_SOLDIER
};
