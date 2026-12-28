use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate that many times" (CR 701.16a, 510.2): one investigation for each damage this creature dealt the player, the trigger's
/// amount (`.damage_amount()`, CR 603.2c), each making its own Clue. The trigger fires only for damage above 0.
fn investigate_that_many_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.matched_damage_amount() {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

/// "Whenever you sacrifice a Clue" (CR 701.21a, 603.10a): a Clue of yours that a sacrifice moved from the battlefield, one trigger
/// for each Clue sacrificed (CR 603.2c). Its target, a creature you control, is chosen as the trigger goes on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            investigate_that_many_times,
            "Whenever Piper Wright deals combat damage to a player, investigate that many times.",
        )
        .damage_amount(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            effects::plus_one_counter_on_target,
            "Whenever you sacrifice a Clue, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::PIPER_WRIGHT_PUBLICK_REPORTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
