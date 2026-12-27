use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets Brigone, put a +1/+1 counter on Brigone." (CR 603.2, 601.2c, 122.1). "{T}, Remove a
/// +1/+1 counter from Brigone: Draw a card." (CR 602.1, 118.3): the counter is part of the cost, so with none it can't be activated.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            effects::plus_one_counter_on_this,
            "Heroic \u{2014} Whenever you cast a spell that targets Brigone, put a +1/+1 counter on Brigone.",
        ),
        ability(
            TAP.and(remove_counters(CounterKind::PlusOne, 1)),
            |g, item| effects::draw(g, item, 1),
            "{T}, Remove a +1/+1 counter from Brigone: Draw a card.",
        ),
    ],
    ..oracle::BRIGONE_SOLDIER_OF_MELETIS
};
