use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Amass Zombies 1." then "You and permanents you control gain hexproof until end of turn." (CR 701.47a, 702.11): the amass comes
/// first so the Army it makes or grows is among the permanents that gain hexproof; later permanents do not.
fn amass_then_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass_zombies::<1>(g, item)?;
    effects::you_and_permanents_gain_hexproof_until_end_of_turn(g, item);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], amass_then_hexproof),
    ..oracle::LAZOTEP_PLATING
};
