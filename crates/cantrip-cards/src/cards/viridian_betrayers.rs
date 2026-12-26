use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "This creature has infect as long as an opponent is poisoned" (CR 604.2, 611.3a, layer 6): only the source itself, and only while
/// an opponent of its controller has at least one poison counter, asked again whenever the layers apply.
fn itself_while_an_opponent_is_poisoned(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().opponents(q.controller(source)).any(|p| q.state().player(p).poison() > 0)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself_while_an_opponent_is_poisoned, statics::have_infect, "This creature has infect as long as an opponent is poisoned.")],
    ..oracle::VIRIDIAN_BETRAYERS
};
