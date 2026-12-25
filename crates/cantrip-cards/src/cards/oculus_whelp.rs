use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as you control a transformed permanent" (CR 701.27h, 613.1f), asked each time the layers compute this
/// creature's abilities.
fn you_control_a_transformed_permanent(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && {
        let you = view.state().obj(source).controller;
        let state = view.state();
        state.battlefield().iter().any(|&id| state.obj(id).controller == you && statics::is_a_transformed_permanent(state, id))
    }
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(triggers::THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        you_control_a_transformed_permanent,
        statics::grant_delayed_ability,
        "As long as you control a transformed permanent, this creature has \"When this creature dies, draw a card.\"",
    )],
    ..oracle::OCULUS_WHELP
};
