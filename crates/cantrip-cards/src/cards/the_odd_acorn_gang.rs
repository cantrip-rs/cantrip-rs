use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_of_subtype};
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

const PUMP: &str = "{T}: Target Squirrel gets +2/+2 and gains trample until end of turn. Activate only as a sorcery.";

pub static CARD: CardDef = CardDef {
    // "Squirrels you control have ..." (CR 613.1f, 113.7): the Squirrel is the source and its controller activates it.
    statics: &[static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Squirrel) }>,
        grant_delayed_ability,
        "Squirrels you control have \"{T}: Target Squirrel gets +2/+2 and gains trample until end of turn. Activate only as a sorcery.\"",
    )],
    delayed: &[ability(TAP, effects::target_creature_gets_and_gains_trample::<2, 2>, PUMP)
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Squirrel) }>)])
        .sorcery_speed()],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Squirrel) }>),
        effects::draw_a_card,
        "Whenever one or more Squirrels you control deal combat damage to a player, draw a card.",
    )
    .sums_per_subject()],
    ..oracle::THE_ODD_ACORN_GANG
};
