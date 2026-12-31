use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{library, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player exiles the top card of their library. Until that player's next end step, they may play that card without paying its
/// mana cost" (CR 118.9, 601.3, 305.1): the permission is that player's, whose turns and land plays it waits for.
fn exile_and_play_for_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::UntilNextEndStepOf(player), ..PlayGrant::CAST };
        library::exile_top_may_play(g, player, 1, player, grant);
    }
    Ok(())
}

fn create_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::target_player_creates_treasures(g, item, 0, 2)
}

static MODAL: ModalDef = modes(&[
    mode(exile_and_play_for_free, "Target player exiles the top card of their library. Until that player's next end step, they may play that card without paying its mana cost.")
        .targets(&[targets::PLAYER]),
    mode(create_two_treasures, "Target player creates two Treasure tokens.").targets(&[targets::PLAYER_OTHER_THAN_THOSE_CHOSEN]),
])
.up_to_if(targets::two_players_can_be_targeted, 2);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When Casey & Raph enter, choose one or both. Each mode must target a different player.\n\u{2022} Target player exiles the top card of their library. Until that player's next end step, they may play that card without paying its mana cost.\n\u{2022} Target player creates two Treasure tokens.",
    )],
    ..oracle::CASEY_RAPH_HOTHEADS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
