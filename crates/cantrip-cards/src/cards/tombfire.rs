use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_mechanics::graveyards;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player exiles all cards with flashback from their graveyard." Every card in the target player's graveyard that has
/// flashback, its own or given to it there (Snapcaster Mage), exiled together; a target that is no longer legal exiles nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    graveyards::target_player_exiles_all_from_graveyard(g, item, flashback::has_flashback)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::TOMBFIRE };
