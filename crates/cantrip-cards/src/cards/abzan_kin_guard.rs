use cantrip_api::*;
use cantrip_mechanics::statics::have_lifelink;
use cantrip_oracle as oracle;

/// "This creature ... as long as you control a white or black permanent" (CR 604.1, 613.1f): the creature itself, while its
/// controller controls a permanent of either color, whatever its card types, itself among them. Both colors are words of its
/// text (CR 612.2).
fn itself_while_you_control_a_white_or_black_permanent(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let words = q.words(source);
    let (white, black) = (words.color(Color::White), words.color(Color::Black));
    affected == source
        && q.state().battlefield().iter().any(|&id| {
            let colors = q.chars(id).colors;
            q.controller(id) == q.controller(source) && (colors.has(white) || colors.has(black))
        })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_a_white_or_black_permanent,
        have_lifelink,
        "This creature has lifelink as long as you control a white or black permanent.",
    )],
    ..oracle::ABZAN_KIN_GUARD
};
