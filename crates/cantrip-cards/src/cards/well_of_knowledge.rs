use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "...but only during their draw step" (CR 504.1, 602.5): the activating player's own draw step, asked as they activate.
fn during_their_draw_step(q: &dyn Query, asker: &Asker) -> bool {
    q.state().turn.step() == Step::Draw && q.state().turn.active == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        |g, item| effects::draw(g, item, 1),
        "{2}: Draw a card. Any player may activate this ability but only during their draw step.",
    )
    .condition(during_their_draw_step)
    .any_player_may_activate()],
    ..oracle::WELL_OF_KNOWLEDGE
};
