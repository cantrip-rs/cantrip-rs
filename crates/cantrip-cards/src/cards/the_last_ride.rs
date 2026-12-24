use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{itself, minus_x_x_where_x_is_your_life_total};
use cantrip_oracle as oracle;

/// The -X/-X works whether or not the Vehicle is a creature (CR 604.1).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        minus_x_x_where_x_is_your_life_total,
        "The Last Ride gets -X/-X, where X is your life total.",
    )],
    abilities: &[
        ability(cost("{2}{B}").and(life(2)), |g, item| effects::draw(g, item, 1), "{2}{B}, Pay 2 life: Draw a card."),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::THE_LAST_RIDE
};
