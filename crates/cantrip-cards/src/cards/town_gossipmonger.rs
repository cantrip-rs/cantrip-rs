use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, statics::{attacks_each_combat_if_able, itself}, untapped_you_control};
use cantrip_oracle as oracle;

/// Incited Rabble: "This creature attacks each combat if able" (CR 508.1d), given to itself by a static as Amarant Coral does.
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    abilities: &[ability(cost("{2}"), effects::this_gets::<1, 0>, "{2}: This creature gets +1/+0 until end of turn.")],
    ..oracle::INCITED_RABBLE
};

/// "{T}, Tap an untapped creature you control: Transform this creature." (CR 602.2b, 118.3). The creature tapped for {T}
/// is already tapped, so the other creature tapped for the cost is another one, as Tradewind Rider's cost also requires.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(Cost::tap_untapped(1, untapped_you_control::<{ card_types(&[CardType::Creature]) }>)),
        effects::transform_self,
        "{T}, Tap an untapped creature you control: Transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::TOWN_GOSSIPMONGER
};
