use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "You may pay {0} rather than pay the power-up cost of the first power-up ability you activate during each of your turns" (CR
/// 118.9, 602.2b): an alternative cost of an ability its controller activates during their own turn, on any permanent. The first is
/// counted over every power-up ability they activated this turn, whether this was there or not and whatever was paid for it.
fn free_first_power_up(q: &dyn Query, asker: &Asker, activator: PlayerId, _: ObjectId, def: &ActivatedDef) -> Option<ManaCost> {
    (def.power_up
        && activator == asker.controller
        && q.state().turn.active == asker.controller
        && !history::activated_a_power_up_ability_this_turn(q, activator))
    .then_some(ManaCost::ZERO)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card.")],
    ability_alternatives: &[free_first_power_up],
    ..oracle::ADVANCING_THE_SPIRIT
};
