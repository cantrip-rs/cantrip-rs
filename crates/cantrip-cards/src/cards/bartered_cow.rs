use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies and when you discard this card" (CR 603.2, 113.6k): one ability with two trigger conditions. The death
/// is looked back at from the battlefield (CR 603.10a); the discard triggers in whatever zone the card ends in.
fn this_dies_or_you_discard_it(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_dies(q, source, event).or_else(|| triggers::you_discard_this(q, source, event))
}

/// The two conditions together. `WHERE_A_DISCARD_ENDS` holds the battlefield, where the death triggers, too.
const THIS_DIES_OR_YOU_DISCARD_IT: Trigger =
    when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DISCARDED.0), this_dies_or_you_discard_it).functions_in(WHERE_A_DISCARD_ENDS);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES_OR_YOU_DISCARD_IT,
        tokens::create_a_food_token,
        "When this creature dies and when you discard this card, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )],
    ..oracle::BARTERED_COW
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
