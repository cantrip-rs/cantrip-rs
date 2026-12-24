use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::TAPPED, triggers::opponents_creature_becomes_tapped_other_than_as_a_declared_attacker),
            effects::may_draw_a_card,
            "Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, you may draw a card.",
        ),
        ability(cost("{4}{U}"), effects::tap_targets, "{4}{U}: Tap target creature without flying.")
            .targets(&[targets::CREATURE_WITHOUT_FLYING]),
    ],
    ..oracle::VERITY_CIRCLE
};
