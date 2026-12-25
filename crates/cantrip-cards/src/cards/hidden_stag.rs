use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_an_enchantment, becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "If this permanent is a creature" (CR 603.4).
fn this_is_a_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::LAND_PLAYED, triggers::an_opponent_plays_a_land),
            |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 2, &[Subtype::Elk, Subtype::Beast])),
            "Whenever an opponent plays a land, if this permanent is an enchantment, it becomes a 3/2 Elk Beast creature.",
        )
        .condition(this_is_an_enchantment),
        triggered(
            when_asked(EventMask::LAND_PLAYED, triggers::you_play_a_land),
            becomes_an_enchantment,
            "Whenever you play a land, if this permanent is a creature, it becomes an enchantment.",
        )
        .condition(this_is_a_creature),
    ],
    ..oracle::HIDDEN_STAG
};
