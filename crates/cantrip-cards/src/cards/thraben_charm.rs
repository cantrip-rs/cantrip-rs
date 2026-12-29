use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, targets};
use cantrip_oracle as oracle;

/// "Thraben Charm deals damage equal to twice the number of creatures you control to target creature." (CR 120.3, 608.2h):
/// counted as it resolves.
fn twice_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = 2 * creatures_you_control(g, item.controller) as u32;
    g.damage(item.object, Target::Object(creature), amount);
    Ok(())
}

/// "Choose one" (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(twice_your_creatures, "Thraben Charm deals damage equal to twice the number of creatures you control to target creature.")
        .targets(&[targets::CREATURE]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::exile_target_players_graveyards, "Exile any number of target players' graveyards.")
        .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::THRABEN_CHARM };
