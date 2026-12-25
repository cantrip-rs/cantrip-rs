use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_oracle as oracle;

/// "If you would draw a card, you may skip that draw instead." (CR 614.1a, 614.6, 121.6): one draw, judged as it is about to be
/// made, skipped if its controller chooses to; the draw is not made, so nothing else about it happens.
const SKIP_THAT_DRAW: Question = Question::new("SkipDraw", "skip that draw instead?", "", "Skip the draw", "Draw a card");

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw_a_card, instead_of_drawing, "skips that draw instead")
        .optional(&SKIP_THAT_DRAW)],
    ..oracle::OBSTINATE_FAMILIAR
};
