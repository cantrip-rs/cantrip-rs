use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "If an opponent controls a Swamp and you control a Forest, you may cast this spell without paying its mana cost." (CR 118.9,
/// 601.2b): the way's condition, asked of the caster. A Forest the caster controls (`statics::you_control_a`, the layers as they
/// are now) and a Swamp an opponent controls, read through the words of this spell's text (CR 612.2); a Swamp the caster controls
/// does not count.
fn an_opponent_controls_a_swamp_and_you_control_a_forest(q: &dyn Query, asker: &Asker) -> bool {
    let swamp = q.words(asker.source).subtype(Subtype::Swamp);
    statics::you_control_a::<{ lands::sub(Subtype::Forest) }>(q, asker)
        && q.state().opponents(asker.controller).any(|opponent| q.permanents_of(opponent).into_iter().any(|id| q.chars(id).has_subtype(swamp)))
}

pub static CARD: CardDef = CardDef {
    // "Target player gains 6 life." (CR 119.3): the first targeted player (`targets::PLAYER`).
    spell: spell(&[targets::PLAYER], effects::target_player_gains::<6>),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(an_opponent_controls_a_swamp_and_you_control_a_forest)],
    ..oracle::REFRESHING_RAIN
};
