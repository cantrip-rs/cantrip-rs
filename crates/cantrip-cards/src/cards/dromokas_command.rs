use cantrip_api::*;
use cantrip_mechanics::{effects, fight, prevention, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an enchantment of their choice." (CR 701.21a, 608.2b): a player with none sacrifices nothing.
fn player_sacrifices_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Enchantment))?;
    Ok(())
}

/// "Choose two -" (CR 700.2, 608.2c): two different modes, each with its own targets, followed in printed order. "Prevent all
/// damage target instant or sorcery spell would deal this turn" (CR 615.1) is of the damage that spell is the source of, not of
/// what creatures it has fight deal (the ruling); `granted_preventions` below, not the function's name, says that it is all the
/// spell's damage, combat damage or not.
static MODAL: ModalDef = modes(&[
    mode(prevention::all_combat_damage_dealt_by_target_this_turn, "Prevent all damage target instant or sorcery spell would deal this turn.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL]),
    mode(player_sacrifices_an_enchantment, "Target player sacrifices an enchantment of their choice.").targets(&[targets::PLAYER]),
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    mode(fight::first_target_fights_second, "Target creature you control fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage dealt by that spell",
        text: "Prevent all damage target instant or sorcery spell would deal this turn.",
        ..prevention::DAMAGE_DEALT_BY
    }],
    ..oracle::DROMOKAS_COMMAND
};
