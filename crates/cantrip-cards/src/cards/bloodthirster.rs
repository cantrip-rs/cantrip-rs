use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

/// "Untap it. After this phase, there is an additional combat phase" (CR 701.26b, 500.8): it is this creature.
fn untap_this_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.untap(item.object);
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        untap_this_and_add_a_combat_phase,
        "Whenever this creature deals combat damage to a player, untap it. After this phase, there is an additional combat phase.",
    )],
    attack_rules: &[combat::this_cant_attack_a_player_it_attacked_this_turn],
    ..oracle::BLOODTHIRSTER
};
