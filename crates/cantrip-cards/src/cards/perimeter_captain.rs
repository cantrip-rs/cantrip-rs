use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature you control with defender blocks" (CR 509.1, 509.3a, 603.2): once for each such blocker's declaration,
/// this one included. A blocker controlled by an opponent does not count, and neither does a creature without defender.
fn defender_you_control_blocks(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, declared: true, .. } => {
            let controller = q.state().obj(source).controller;
            let chars = q.chars(*blocker);
            if q.state().obj(*blocker).controller == controller && chars.is(CardType::Creature) && chars.has(Keyword::Defender) {
                Fired::PLAIN
            } else {
                None
            }
        }
        _ => None,
    }
}

/// "Whenever a creature you control with defender blocks, you may gain 2 life." (CR 603.2, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BLOCKS, defender_you_control_blocks),
        effects::may_gain_life_amount::<2>,
        "Whenever a creature you control with defender blocks, you may gain 2 life.",
    )],
    ..oracle::PERIMETER_CAPTAIN
};
