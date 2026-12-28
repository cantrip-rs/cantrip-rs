use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Zombie dies" (CR 700.4, 700.7, 603.10a): any player's Zombie, as it last was on the
/// battlefield, "Zombie" read through the words of the text (CR 612); this creature whatever its types.
fn this_or_another_zombie_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        q.chars(old).has_subtype(q.words(me.source).subtype(Subtype::Zombie))
    })?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_zombie_dies),
        effects::each_opponent_loses_1_life,
        "Whenever this creature or another Zombie dies, each opponent loses 1 life.",
    )],
    ..oracle::VENGEFUL_DEAD
};
