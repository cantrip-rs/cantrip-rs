use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Sneak Attack — Whenever this creature attacks, roll a d20." 1—9 it gains deathtouch until end of turn; 10—19 it gets +1/+0 and
/// gains deathtouch until end of turn; 20 it gets +3/+0 and gains first strike and deathtouch until end of turn.
fn sneak_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::this_gains_until_end_of_turn(g, item, Keyword::Deathtouch),
        10..=19 => effects::this_gets_and_gains(g, item, 1, 0, Keyword::Deathtouch),
        20 => {
            // One instruction: the +3/+0 and both keywords are one change to this creature (CR 608.2c), and each does nothing once it has left the battlefield (CR 400.7).
            g.one_instruction(&mut |g| {
                effects::pump_self::<3, 0>(g, item)?;
                if g.is_on_battlefield(item.object) {
                    effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::FirstStrike);
                    effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Deathtouch);
                }
                Ok(())
            })
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        sneak_attack,
        "Sneak Attack \u{2014} Whenever this creature attacks, roll a d20. 1\u{2014}9 | This creature gains deathtouch until end of turn. 10\u{2014}19 | It gets +1/+0 and gains deathtouch until end of turn. 20 | It gets +3/+0 and gains first strike and deathtouch until end of turn.",
    )],
    ..oracle::LIGHTFOOT_ROGUE
};
