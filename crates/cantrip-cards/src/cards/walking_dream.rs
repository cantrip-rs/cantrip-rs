use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// Creatures [player] controls, read through the layers (CR 613.1): the battlefield's creatures under that player's control.
fn creatures_controlled_by(q: &dyn LayerQuery, player: PlayerId) -> usize {
    let state = q.state();
    state.battlefield().iter().filter(|&&id| state.obj(id).controller == player && q.chars(id).is(CardType::Creature)).count()
}

/// "This creature doesn't untap during your untap step if an opponent controls two or more creatures" (CR 502.3): itself, while some
/// opponent of its controller controls two or more creatures.
fn itself_while_an_opponent_controls_two_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().opponents(q.controller(source)).any(|opponent| creatures_controlled_by(q, opponent) >= 2)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_an_opponent_controls_two_creatures,
        statics::does_not_untap,
        "This creature doesn't untap during your untap step if an opponent controls two or more creatures.",
    )],
    ..oracle::WALKING_DREAM
};
