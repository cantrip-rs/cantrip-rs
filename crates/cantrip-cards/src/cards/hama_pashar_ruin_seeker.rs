use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Room abilities of dungeons you own trigger an additional time" (CR 603.2d, 309.4c): the ability's source is a dungeon card its
/// controller owns. The same room's ability triggers again; the venture marker moves once (the 2021-07-23 ruling).
fn room_of_a_dungeon_you_own(q: &dyn Query, asker: &Asker, _: &Event, triggering: &Triggering) -> bool {
    q.obj(triggering.source).owner == asker.controller && q.chars(triggering.source).is(CardType::Dungeon)
}

pub static CARD: CardDef = CardDef { additional_triggers: &[room_of_a_dungeon_you_own], ..oracle::HAMA_PASHAR_RUIN_SEEKER };
