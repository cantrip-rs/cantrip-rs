use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player returns each commander they control from the battlefield to the command zone" (CR 903.3d): every commander under their
/// control, whoever owns it, all at once and each to its owner's command zone. They are put there from the battlefield, so they
/// don't die (CR 700.4). "Draw a card" is an instruction of its own after it.
fn commanders_to_the_command_zone_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let commanders: Vec<(ObjectId, Zone)> =
            g.permanents_of(player).into_iter().filter(|&id| g.obj(id).commander).map(|id| (id, Zone::COMMAND)).collect();
        g.move_together(&commanders, MoveReason::Other);
        g.end_sentence();
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::PLAYER], commanders_to_the_command_zone_then_draw), ..oracle::LEADERSHIP_VACUUM };
