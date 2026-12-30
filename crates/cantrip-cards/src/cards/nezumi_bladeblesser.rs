use cantrip_api::*;
use cantrip_mechanics::statics::{have_deathtouch, have_menace, itself_while_you_control_an_artifact};
use cantrip_oracle as oracle;

/// "as long as you control an enchantment" (CR 613.1f): only the creature itself, asked whenever characteristics are computed.
fn itself_while_you_control_an_enchantment(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    affected == source && q.state().battlefield().iter().any(|&id| q.controller(id) == you && q.chars(id).is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_while_you_control_an_artifact, have_deathtouch, "This creature has deathtouch as long as you control an artifact."),
        static_ability(Layer::Ability, itself_while_you_control_an_enchantment, have_menace, "This creature has menace as long as you control an enchantment."),
    ],
    ..oracle::NEZUMI_BLADEBLESSER
};
