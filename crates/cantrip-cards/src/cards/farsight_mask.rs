use cantrip_api::*;
use cantrip_mechanics::{effects, source_is_untapped};
use cantrip_oracle as oracle;

/// "Whenever a source an opponent controls deals damage to you" (CR 120.2, 603.2): combat damage or not, each source a trigger of its
/// own (CR 603.2c), judged by who controlled the source as it dealt the damage.
fn an_opponents_source_damages_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { target: Target::Player(player), controller, .. } = event else { return None };
    if *player == me.controller && q.state().opponents(me.controller).any(|p| p == *controller) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, an_opponents_source_damages_you),
        effects::may_draw_a_card,
        "Whenever a source an opponent controls deals damage to you, if this artifact is untapped, you may draw a card.",
    )
    .condition(source_is_untapped)],
    ..oracle::FARSIGHT_MASK
};
