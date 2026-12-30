use cantrip_api::*;
use cantrip_mechanics::{affinity, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Knight) }>],
    abilities: &[
        triggered(
            triggers::LEGENDARY_SPELL_YOU_CAST,
            tokens::create_a_knight,
            "Whenever you cast a legendary spell, create a 2/2 white Knight creature token with vigilance.",
        ),
        ability(cost("{3}{W}").and(TAP), tokens::create_a_knight, "{3}{W}, {T}: Create a 2/2 white Knight creature token with vigilance."),
    ],
    statics: &[statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    ..oracle::THE_CIRCLE_OF_LOYALTY
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
