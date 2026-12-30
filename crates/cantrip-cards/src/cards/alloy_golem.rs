use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "This creature is the chosen color" (CR 105.3, 613.1e): the chosen color replaces the colors it has. With no color chosen nothing changes (CR 607.5a).
fn becomes_the_chosen_color(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = q.state().chosen_color(q.linked_to(source)) {
        chars.colors = ColorSet::of(color);
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[static_ability(Layer::Color, statics::itself, becomes_the_chosen_color, "This creature is the chosen color.")],
    ..oracle::ALLOY_GOLEM
};
