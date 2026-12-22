use cantrip_api::*;
use cantrip_mechanics::{reconfigure, triggers};
use cantrip_oracle as oracle;

/// "... add an amount of {G} equal to its power." (CR 106.4): the attacking creature's power, read as the ability resolves
/// (CR 608.2h). "Until end of turn, you don't lose this mana as steps and phases end" (CR 500.5): the mana stays in the pool.
fn add_green_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let power = g.chars(attacker).power.unwrap_or(0).max(0);
    g.add_mana_until_end_of_turn(item.controller, Mana::G, power as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power. Until end of turn, you
        // don't lose this mana as steps and phases end." (CR 508.1m, 106.4, 500.5).
        triggered(
            triggers::THIS_OR_EQUIPPED_CREATURE_ATTACKS,
            add_green_equal_to_its_power,
            "Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power. Until end of turn, you don't lose this mana as steps and phases end.",
        )
        .produces_mana(),
        // "Reconfigure {3}" (CR 702.151a): attach to a creature you control, or unattach; only as a sorcery.
        reconfigure::attach(mana("{3}"), "Reconfigure {3} ({3}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{3}"), "Reconfigure {3} ({3}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[reconfigure::NOT_A_CREATURE_WHILE_ATTACHED],
    reconfigure: true,
    ..oracle::TANUKI_TRANSPLANTER
};
