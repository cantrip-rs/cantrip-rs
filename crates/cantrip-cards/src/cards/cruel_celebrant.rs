use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever this creature or another creature or planeswalker you control dies" (CR 700.4, 603.10a, 700.7): looked back on as
    // it last was, under its controller then; "this creature" is this object whatever its types, and one that was both a creature
    // and a planeswalker is one event, so it triggers once (the rulings). Several dying at once, this one among them, trigger it
    // once each (CR 603.2c).
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_PLANESWALKER }>),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever this creature or another creature or planeswalker you control dies, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::CRUEL_CELEBRANT
};
