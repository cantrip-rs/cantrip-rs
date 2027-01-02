use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Destroy all permanents other than this Equipment." (CR 701.8a, 101.4): every other permanent at once, the equipped creature
/// among them. "This Equipment" is the object the ability came from: one that left and came back is another (CR 400.7).
fn destroy_everything_else(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| id != item.object).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            destroy_everything_else,
            "Whenever equipped creature deals combat damage to a player, destroy all permanents other than this Equipment.",
        ),
        equip(mana("{5}"), "Equip {5}"),
    ],
    ..oracle::WORLDSLAYER
};
