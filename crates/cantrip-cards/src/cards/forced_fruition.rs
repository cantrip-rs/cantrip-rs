use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell, that player draws seven cards." (CR 121.1): the caster draws, not the controller, and
/// the draw is not optional.
fn caster_draws_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(caster) = item.subject.player() {
        g.draw(caster, 7);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        caster_draws_seven,
        "Whenever an opponent casts a spell, that player draws seven cards.",
    )],
    ..oracle::FORCED_FRUITION
};
