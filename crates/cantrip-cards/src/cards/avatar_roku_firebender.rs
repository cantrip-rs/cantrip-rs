use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Add six {R}. Until end of combat, you don't lose this mana as steps end." (CR 106.4, 511.3).
fn six_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_until_end_of_combat(item.controller, Mana::R, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::A_PLAYER_ATTACKS,
            six_red,
            "Whenever a player attacks, add six {R}. Until end of combat, you don't lose this mana as steps end.",
        ),
        ability(cost("{R}{R}{R}"), effects::target_creature_gets::<3, 0>, "{R}{R}{R}: Target creature gets +3/+0 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::AVATAR_ROKU_FIREBENDER
};
