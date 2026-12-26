use cantrip_api::*;
use cantrip_mechanics::{attractions, statics::{have_menace, plus_pt}};
use cantrip_oracle as oracle;

/// "As long as you control three or more Attractions" (CR 604.1, 613.1f) as `StaticDef::affects`: only Spinnerette itself, and only
/// while its controller controls three or more Attractions (CR 205.3g), each read through the layers as the earlier layers left
/// them. An opponent's Attraction is not one "you control".
fn itself_while_you_control_three_or_more_attractions(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if affected != source {
        return false;
    }
    let state = q.state();
    let you = state.obj(source).controller;
    state.battlefield().iter().filter(|&&id| state.obj(id).controller == you && q.chars(id).has_subtype(Subtype::Attraction)).count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION],
    statics: &[
        // "As long as you control three or more Attractions, Spinnerette gets +2/+0 and has menace." (CR 613.4c, 613.1f)
        static_ability(
            Layer::PtModify,
            itself_while_you_control_three_or_more_attractions,
            plus_pt::<2, 0>,
            "As long as you control three or more Attractions, Spinnerette gets +2/+0.",
        ),
        static_ability(
            Layer::Ability,
            itself_while_you_control_three_or_more_attractions,
            have_menace,
            "As long as you control three or more Attractions, Spinnerette has menace.",
        ),
    ],
    ..oracle::SPINNERETTE_ARACHNOBAT
};
