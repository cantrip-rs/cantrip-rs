use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// "Skip your draw step." (CR 614.10): a mandatory skip for the controller of this enchantment only.
fn skip_draw(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller
}

pub static CARD: CardDef = CardDef {
    // "At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn" (CR 305.1,
    // 514.2): both cards leave together, and each that reached exile may be played until the cleanup step of this turn.
    abilities: &[triggered(
        YOUR_UPKEEP,
        |g: &mut dyn Game, item: &StackItem| {
            library::exile_top_play_this_turn(g, item.controller, 2);
            Ok(())
        },
        "At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn.",
    )],
    skip_steps: &[SkipStep { applies: skip_draw, step: Step::Draw }],
    ..oracle::WILD_WASTELAND
};
