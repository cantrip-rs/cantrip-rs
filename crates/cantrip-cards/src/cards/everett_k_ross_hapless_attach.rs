use cantrip_api::*;
use cantrip_mechanics::statics::{have_lifelink, plus_pt, your_commander_creatures};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Commander creatures you control get +1/+1 and have lifelink." (CR 903.3, 613.1f, 613.6): one effect in two layers. The
/// lifelink is the ability part, so it goes first; the +1/+1 is over the same creatures, in the later layer.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_commander_creatures, have_lifelink, "Commander creatures you control have lifelink."),
        static_ability(Layer::PtModify, your_commander_creatures, plus_pt::<1, 1>, "Commander creatures you control get +1/+1.").continues(),
    ],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::an_opponent_attacks_you_with_two_or_more_creatures),
        |g, item| effects::draw(g, item, 1),
        "Whenever an opponent attacks you with two or more creatures, draw a card.",
    )],
    ..oracle::EVERETT_K_ROSS_HAPLESS_ATTACH
};
