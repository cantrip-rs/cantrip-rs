use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new(
    "Draw",
    "draw a card for each Shrine you control, then discard a card?",
    "If you draw, you discard a card",
    "Draw",
    "Don't draw",
);

/// "You may draw X cards, where X is the number of Shrines you control. If you do, discard a card." (CR 608.2h, 118.12): X
/// is counted as the ability resolves and "if you do" asks whether its controller chose to, so with no Shrine left they may
/// draw no cards and discard one (the ruling).
fn draw_for_shrines_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    if effects::may_draw(g, item.controller, item.object, x, &DRAW)? {
        g.end_sentence();
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        draw_for_shrines_then_discard,
        "At the beginning of your first main phase, you may draw X cards, where X is the number of Shrines you control. If you do, discard a card.",
    )],
    ..oracle::SANCTUM_OF_CALM_WATERS
};
