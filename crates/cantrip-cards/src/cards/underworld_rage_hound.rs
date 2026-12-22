use cantrip_api::*;
use cantrip_mechanics::escape;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ways: &[escape::way(mana("{3}{R}"), 3, "Escape—{3}{R}, Exile three other cards from your graveyard")],
    enters: Some(escape::escapes_with::<1>),
    ..oracle::UNDERWORLD_RAGE_HOUND
};
