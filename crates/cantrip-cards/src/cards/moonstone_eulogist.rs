use cantrip_api::*;
use cantrip_mechanics::triggers::{CREATURE_AN_OPPONENT_CONTROLS_DIES, YOU_SACRIFICE_AN_ARTIFACT};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls dies, you create a Blood token." (CR 700.4, 603.10a, 111.10g): the Blood token goes
/// to the Eulogist's controller, once for each opposing creature that dies.
/// "Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you gain 1 life." (CR 701.21a, 603.2, 122.1, 119.3):
/// a Blood token or any other artifact sacrificed by its controller counts, as the sacrifice is made.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_AN_OPPONENT_CONTROLS_DIES,
            |g, item| tokens::create_blood(g, item.controller),
            "Whenever a creature an opponent controls dies, you create a Blood token.",
        ),
        triggered(
            YOU_SACRIFICE_AN_ARTIFACT,
            effects::plus_one_counter_on_this_and_gain_a_life,
            "Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you gain 1 life.",
        ),
    ],
    ..oracle::MOONSTONE_EULOGIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
