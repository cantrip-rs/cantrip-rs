use cantrip_api::*;
use cantrip_mechanics::dash;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
        dash::HASTE,
    ],
    ways: &[
        dash::way(mana("{3}{R}"), "Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)"),
    ],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::SPRINTING_WARBRUTE
};
