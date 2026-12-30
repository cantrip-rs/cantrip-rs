use cantrip_api::*;
use cantrip_mechanics::{battle_cry, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "This creature gains battle cry until end of turn" (CR 611.2a, 613.1f): the card's delayed ability 0, battle cry's trigger, is
/// added to this creature as an ability of its own until the cleanup step (CR 611.2c), so its controller controls the triggers.
fn this_gains_battle_cry_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        this_gains_battle_cry_until_end_of_turn,
        "Landfall \u{2014} Whenever a land you control enters, this creature gains battle cry until end of turn.",
    )],
    delayed: &[battle_cry::TRIGGER],
    ..oracle::RECKLESS_PYROSURFER
};
