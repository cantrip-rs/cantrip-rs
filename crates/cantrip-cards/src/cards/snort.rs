use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

/// "Each player may discard their hand and draw five cards. Then Snort deals 5 damage to each opponent who discarded their hand this way"
/// (CR 101.4, 120.3): to those of its controller's opponents who chose to, all at once.
fn discard_draw_five_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = effects::each_player_may_discard_hand_and_draw_five(g, item)?;
    let damage: Vec<(ObjectId, Target, u32)> = g
        .state()
        .opponents(item.controller)
        .filter(|player| discarded.contains(player))
        .map(|player| (item.object, Target::Player(player), 5))
        .collect();
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], discard_draw_five_then_damage),
    ways: &[flashback::way(cost("{5}{R}"), "Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::SNORT
};
