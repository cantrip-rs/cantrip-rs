use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You gain 1 life for each spell you've cast this turn" (CR 119.3, 601.2i): counted as the ability resolves, so the spell that
/// triggered it, the spells cast earlier this turn (before this artifact was on the battlefield, or countered since) and any cast
/// in response all count; an opponent's spells and copies (never cast, CR 707.10) do not.
fn gain_1_life_for_each_spell_you_cast_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spells = g.history().casts_by(item.controller).count();
    g.gain_life(item.controller, spells as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL,
            gain_1_life_for_each_spell_you_cast_this_turn,
            "Whenever you cast a spell, you gain 1 life for each spell you've cast this turn.",
        ),
        ability(life(50), effects::damage_first_target::<50>, "Pay 50 life: This artifact deals 50 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::AETHERFLUX_RESERVOIR
};
